// Windows loopback bench for the staged Streets host and snapshotting net_probe.
// Run with node and pass the path to openssl.exe. This is a transport experiment.
import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { createHash, X509Certificate } from "node:crypto";
import { once } from "node:events";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { createConnection, createServer } from "node:net";
import { join } from "node:path";
import { fileURLToPath } from "node:url";
import { connect, createServer as createTlsServer } from "node:tls";
import { setTimeout as delay } from "node:timers/promises";

const openssl = process.argv[2];
assert(openssl, "Pass the path to openssl.exe");
const stage = fileURLToPath(new URL("../src-tauri/target/shared-play-streets-game/", import.meta.url));
const gameHash = createHash("sha256").update(readFileSync(join(stage, "bin", "monopolystreets.exe"))).digest("hex");
assert.equal(gameHash, "101f227991d09406bd073df4cbd8ecf9b50be7dee5860c6d487335af98d69d9b",
  "Use the documented loopback-only Streets host build");
const runs = join(stage, "runs");
mkdirSync(runs, { recursive: true });
const run = mkdtempSync(join(runs, "tls-"));
const loopback = "127.0.0.1";
const servers = [];
const sockets = new Set();
const processes = [];
console.log(`Bench output ${run}`);

function identity(name, usage) {
  const keyPath = join(run, `${name}.key`);
  const certPath = join(run, `${name}.crt`);
  try {
    execFileSync(openssl, [
      "req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:P-256",
      "-noenc", "-days", "1", "-subj", `/CN=${name}`,
      "-addext", "subjectAltName=DNS:localhost", "-addext", `extendedKeyUsage=${usage}`,
      "-keyout", keyPath, "-out", certPath,
    ], { timeout: 5000, windowsHide: true });
    const cert = readFileSync(certPath);
    return { key: readFileSync(keyPath), cert, fingerprint: new X509Certificate(cert).fingerprint256 };
  } finally {
    rmSync(keyPath, { force: true });
    rmSync(certPath, { force: true });
  }
}

async function listen(server) {
  servers.push(server);
  server.listen(0, loopback);
  await once(server, "listening");
  return server.address().port;
}

function track(socket) {
  sockets.add(socket);
  socket.on("error", () => socket.destroy());
  socket.once("close", () => sockets.delete(socket));
  return socket;
}

function link(a, b) {
  a.setNoDelay(true);
  b.setNoDelay(true);
  a.once("close", () => b.destroy());
  b.once("close", () => a.destroy());
  a.pipe(b);
  b.pipe(a);
}

function launch(name, args) {
  const child = spawn(join(stage, "bin", name), args, { cwd: run, windowsHide: true });
  const result = { child, stdout: "", stderr: "" };
  child.stdout.on("data", (chunk) => { result.stdout += chunk; });
  child.stderr.on("data", (chunk) => { result.stderr += chunk; });
  result.done = new Promise((resolve) => {
    child.once("error", (error) => { result.stderr += error.message; });
    child.once("close", (code) => resolve(code));
  });
  processes.push(result);
  return result;
}

async function until(condition, description, timeout = 15_000) {
  const deadline = Date.now() + timeout;
  while (!condition()) {
    assert(Date.now() < deadline, `Timed out waiting for ${description}`);
    await delay(50);
  }
}

try {
  const reservation = createServer();
  const gamePort = await listen(reservation);
  await new Promise((resolve, reject) => reservation.close((error) => error ? reject(error) : resolve()));
  const gameLog = join(run, "game.log");
  const hostInput = join(run, "host-input.txt");
  writeFileSync(hostInput, "# Register the scripted local controller without pressing any buttons.\n");
  const game = launch("monopolystreets.exe", [
    "--net_host", `--net_port=${gamePort}`, "--net_trace_inputs=true",
    "--fullscreen=false", "--mnk_mode=false", `--game_data_root=${join(stage, "game")}`,
    `--user_data_root=${join(run, "profile")}`, `--cache_root=${join(run, "cache")}`,
    `--log_file=${gameLog}`, `--input_script=${hostInput}`,
  ]);
  const readGameLog = () => {
    try { return readFileSync(gameLog, "utf8"); }
    catch (error) { if (error.code !== "ENOENT") throw error; return ""; }
  };
  await until(() => readGameLog().includes(`hosting on port ${gamePort}`), "Streets host");

  const host = identity("host", "serverAuth");
  const first = identity("first", "clientAuth");
  const second = identity("second", "clientAuth");
  const expired = identity("expired", "clientAuth");
  const uninvited = identity("uninvited", "clientAuth");
  const admitted = new Map([
    [first.fingerprint, Date.now() + 60_000],
    [second.fingerprint, Date.now() + 60_000],
    [expired.fingerprint, Date.now() - 1],
  ]);
  const active = new Map();
  let opened = 0;
  const tlsPort = await listen(createTlsServer({
    cert: host.cert, key: host.key,
    ca: [first.cert, second.cert, expired.cert, uninvited.cert],
    requestCert: true, rejectUnauthorized: true,
    minVersion: "TLSv1.3", handshakeTimeout: 5_000,
  }, (socket) => {
    track(socket);
    const fingerprint = socket.getPeerCertificate()?.fingerprint256;
    const deadline = admitted.get(fingerprint);
    if (!socket.authorized || deadline === undefined || deadline <= Date.now()) {
      socket.destroy();
      return;
    }
    admitted.delete(fingerprint);
    const gameSocket = track(createConnection({ host: loopback, port: gamePort }));
    const stream = { socket, gameSocket, mediaBytes: 0, inputBytes: 0 };
    active.set(fingerprint, stream);
    socket.once("close", () => active.delete(fingerprint));
    gameSocket.on("data", (chunk) => { stream.mediaBytes += chunk.length; });
    socket.on("data", (chunk) => { stream.inputBytes += chunk.length; });
    opened++;
    link(socket, gameSocket);
  }));

  function connectGuest(guest, ca = host.cert) {
    const socket = track(connect({
      host: loopback, port: tlsPort, servername: "localhost", ca,
      cert: guest?.cert, key: guest?.key, minVersion: "TLSv1.3", rejectUnauthorized: true,
    }));
    socket.setTimeout(5_000, () => socket.destroy());
    return socket;
  }

  async function expectDenied(guest, label, ca) {
    const count = opened;
    const socket = connectGuest(guest, ca);
    let bytes = 0;
    let timedOut = false;
    socket.once("timeout", () => { timedOut = true; });
    socket.on("data", (chunk) => { bytes += chunk.length; });
    await new Promise((resolve) => socket.once("close", resolve));
    assert(!timedOut, `${label} was not closed by the peer`);
    assert.equal(opened, count, `${label} opened a game connection`);
    assert.equal(bytes, 0, `${label} received game data`);
    console.log(`Denied ${label}`);
  }

  await expectDenied(undefined, "missing client certificate");
  await expectDenied(uninvited, "uninvited certificate");
  await expectDenied(expired, "expired admission");
  await expectDenied(first, "untrusted host", uninvited.cert);

  async function startGuest(guest, name, seconds, ...presses) {
    const port = await listen(createServer((local) => {
      track(local);
      const socket = connectGuest(guest);
      link(local, socket);
    }));
    const frame = join(run, `${name}.bmp`);
    const probe = launch("net_probe_live.exe", [loopback, String(port), frame, String(seconds), ...presses]);
    probe.frame = frame;
    return probe;
  }

  const probeA = await startGuest(first, "first", 30, "500:1000");
  await until(() => existsSync(probeA.frame), "first receiver decoding video");
  const probeB = await startGuest(second, "second", 20, "500:2000");
  await until(() => existsSync(probeB.frame), "second receiver decoding video");
  await until(() => {
    const log = readGameLog();
    return log.includes("guest user 1 remote buttons 0x1000") && log.includes("guest user 2 remote buttons 0x2000");
  }, "distinct held controller inputs");
  await expectDenied(first, "duplicate admission while active");

  const streamA = active.get(first.fingerprint);
  const streamB = active.get(second.fingerprint);
  streamA.gameSocket.destroy();
  streamA.socket.destroy();
  await until(() => !active.has(first.fingerprint), "first guest removal");
  await expectDenied(first, "revoked guest reconnect");
  const { mediaBytes, inputBytes } = streamA;
  const continuingBytes = streamB.mediaBytes;
  await until(() => readGameLog().includes("guest user 1 remote buttons 0x0000"), "released guest controller");
  await until(() => streamB.mediaBytes > continuingBytes + 100_000, "continued second stream");
  assert.equal(streamA.mediaBytes, mediaBytes, "Removed guest received more media");
  assert.equal(streamA.inputBytes, inputBytes, "Removed guest sent more input");
  assert.equal(active.get(second.fingerprint), streamB);
  assert.equal(game.child.exitCode, null);
  assert.equal(game.child.signalCode, null);
  console.log("Removed guest 1 while holding A. The game cleared its input and kept streaming to guest 2.");

  const codes = await Promise.all([probeA.done, probeB.done]);
  for (const [index, probe] of [probeA, probeB].entries()) {
    console.log(probe.stdout.trim());
    assert.equal(codes[index], 0, probe.stderr);
    assert.match(probe.stdout, new RegExp(`joined as slot ${index + 1}\\b`));
    assert.match(probe.stdout, /video frames [1-9]\d* \(1280x720\), audio samples [1-9]\d*, peak [1-9]\d*/);
  }
  console.log("Streets TLS bench passed");
} finally {
  for (const socket of sockets) socket.destroy();
  for (const server of servers) server.close();
  for (const { child } of processes) child.kill();
  await Promise.all(processes.map(({ done }) => done));
}
