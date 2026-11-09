# Shared Play dev baseline, 2026-11-08

Status: The local dev server and signed-in debug client started. The owner selected the Monopoly Streets
approach for Shared Play, and the Streets transport passed a Windows loopback test. A solo scripted test
verified distinct controller input in a real local match. The encrypted transport bench also verified targeted
guest removal with two receivers. Drop integration, internet routing and human gameplay remain pending.

## Dev startup and remaining prerequisites

- The owner confirmed local dev database setup and migrations before startup. The server sign-in page returned
  HTTP 200 at http://127.0.0.1:4000. No .env inspection or agent-run database migration.
- The dev app used frontend port 1432, the drop-debug data root, an isolated Tauri identifier
  `org.droposs.client.dev` and no registered desktop deep-link schemes. The first launch closed after opening
  the Store. A second launch stayed up and showed the signed-in Store. Controller/UI interaction was unavailable
  through the Windows UI tooling.
- The R: library mapping was unavailable. The dev server initialized without it, and the client reconciled
  seven missing installation paths in its debug profile. The standalone game test used a local copy.
- The dev ZeroTier controller was unconfigured. The Streets bench uses localhost TCP and needs no overlay.

## Streets loopback transport proof

Run `scripts/shared-play-streets-loopback.ps1` with the path to the supplied Streets `online` directory. It uses
CMake 3.25+, Ninja, a Windows C++23 compiler and Windows SDK. With LLVM, pass the `clang++.exe` and SDK
`rc.exe` paths as `-CxxCompiler` and `-ResourceCompiler`.

The script stages only transport sources, the existing synthetic self-test, and license/notice files under the
ignored native build directory. It checks the original listener before replacing it in the staged copy with an
IPv4 loopback-only bind. The self-test uses port 27361. The local package attributes its launcher, receiver and
game bridge to MonopolyRecompiled commit `04883b4ce07dcea8c82ec2082e8191c6a6ea41c5` and includes GPL-3.0.

The Clang 23.1.5 build passed 1/1 CTest cases in 4.14 seconds with Windows localhost socket access. It decoded
11 synthetic H.264 frames with pixel checks, received PCM audio, verified controller input on the assigned
seat, filled three guest seats, rejected a fourth guest, reused the vacated seat, and observed host shutdown
at a receiver. Media checks used the first receiver. This run did not exercise the game, physical controllers,
active host revocation or simultaneous media delivery to multiple receivers.

Test executable SHA-256: BB2F27CE946E2CA4556A614B9D7F0754694F587BF1D50627D51B5DC321BC8555.

## Solo Streets match proof

Relinked the supplied Windows Streets build with the loopback-only listener and a staged game bridge that
skips LAN discovery. Reused the original build's game objects and ReXGlue 0.10.1 runtime. Copied game data
under the ignored build directory and passed dedicated user-data and cache directories to each run.
The staged host SHA-256 was 101F227991D09406BD073DF4CBD8ECF9B50BE7DEE5860C6D487335AF98D69D9B.

- In the bounded media run, the headless receiver joined slot 1 and decoded 701 frames at 1280×720 in 26
  seconds. It received 1,234,944 audio samples as reported by the probe, with a peak of 16,385. The game logged
  guest button presses and releases and was still running after the receiver exited normally.
- In the match run, the game's scripted controller navigated the menu as Player 1. A headless receiver
  sent X over localhost to join as Player 2, then A to ready up after Player 1. The two tokens were Top Hat
  and Shoe. The stream showed both on the Monopoly City board.
- At the initial dice rolls, guest A left the host's roll prompt open and host A left the guest's prompt
  open. Each player's own controller started and stopped their dice. The match advanced to regular turns
  and the host took its first roll. The game wrote a save into the dedicated profile.
- Receiver frames and logs are in the ignored game-test build directory. The match run stopped after the
  initial turns. Physical gamepads, a full match, reconnect during gameplay, internet access, and Drop
  invitation and removal remain untested.

## Encrypted Streets transport proof

Run `node scripts/shared-play-streets-tls-probe.mjs <path-to-openssl.exe>` after staging the Windows
loopback host and snapshotting receiver from the solo match proof. The script checks the known host
executable's hash before starting it. All listeners bind to localhost. The game and receiver continue to
speak the existing Streets protocol to local bridges. The bridges use TLS 1.3 with temporary certificates
on both sides. The host admits each allowed certificate once before its deadline and opens the associated
game connection only after admission. [Node TLS documentation](https://nodejs.org/api/tls.html)

- Two receivers joined the actual Windows game and decoded 73 and 532 frames at 1280×720. Both received
  nonzero game audio. The host logged different held buttons for guests 1 and 2.
- The test closed only guest 1's game and TLS connections while its A button was held. Streets logged
  that seat returning to neutral. Guest 1's media and input counters stopped, while guest 2's stream
  continued and the game stayed running.
- Missing, uninvited, expired, duplicate and revoked guest credentials opened no game connection.
  The guest also rejected an untrusted host certificate.
- This is a same-PC proof using temporary certificates and in-memory admissions. The dev Drop server
  did not issue them, and the game still chose seats from its available slots. The integration must
  enforce the server's seat reservation and verify real network and latency behavior.

## Drop development preview

The Windows debug app exposes Shared Play under Multiplayer and in the Store's Addons tab. The server
must have both Shared Play migrations and be started with `SHARED_PLAY_ENABLED=true`. If a unique
Streets catalog entry is available, the preview uses its title and ID. It can also use the approved
staged game when the dev catalog is missing that entry. An explicit `SHARED_PLAY_STREETS_GAME_ID`
selects a specific catalog entry.

The source checkout uses `src-tauri/target/shared-play-streets-game` for the staged components.
A Windows debug build also accepts components under `%APPDATA%\drop-debug\shared-play\stage`
when that directory exists. On the guest, put the verified receiver at `stage\bin\streets_net.exe`.
The guest uses that receiver alone. The host uses the verified loopback game, its supporting DLLs and
a local copy of its data. Drop checks both executable hashes before launch. Each host session uses a
separate save and cache directory under `drop-debug/shared-play`.

1. Run the Windows debug app on a paired host and a paired guest, with two different Drop accounts.
2. In Multiplayer, open Shared Play. The host selects a reachable private address and starts Streets.
   Use `127.0.0.1` for a host-only smoke test or a same-PC test with two independent client profiles.
3. Invite the guest by their exact Drop username. On the guest app, open Shared Play and choose Join.
   The server reserves a seat, and the receiver opens after the host confirms the guest's admission.
4. In Streets, start a local game, join the second player and roll the dice with both controllers.
   Remove the guest during the game and verify their stream closes while the host can continue.

The preview uses the native Drop client JWT for coordination and short-lived certificates for TLS.
The host redeems the admission online with Drop once, before it opens the reserved Streets seat.
Server and client leases close stale connections. The preview currently supports explicit loopback,
private LAN and overlay addresses. The regular dev server binds to localhost, so a second device
also needs a reachable HTTPS dev coordination server before it can pair or join.

### Verification on Windows

The normal signed-in dev client launched Streets after the owner applied both migrations. Its game log
showed the local listener and the host controller, and the owner confirmed the game stayed open after
Stop sharing.

A separate same-PC fixture used the native Rust host and receiver bridge with the real Drop route handlers,
disposable PostgreSQL and three fake device identities. It substituted headless video probes for the guest
windows. Both guests decoded 720p video and sent distinct held buttons on seats 1 and 2. Removing guest 1
cleared their held input and closed their receiver. Guest 2 kept receiving frames. The host game was still
running after the fixture stopped sharing. The fixture processes were then stopped.

Two physical devices, physical gamepads and internet routing remain to be verified.

The same-PC fixture also ran with two loopback TCP proxies adding 25 to 40 ms per chunk in each
direction. Both guests decoded real game frames. The fixture stopped forwarding one guest's input
while leaving its TCP connection open. The native bridge closed the stalled guest after 500 ms
without a valid controller update. Streets logged the held button clearing 481 ms after the
fixture started the stall. The other receiver continued decoding new frames. The fixture then
closed its own processes. This exercises delayed and interrupted data on localhost.

## Personal Remote Play isolation

| Resource | Release | Debug/dev |
| --- | --- | --- |
| Native state | Existing drop data root | Existing drop-debug data root |
| Sunshine HTTP / web API | 47989 / 47990 | 48989 / 48990 |
| Windows firewall rules | Existing Drop Sunshine names/ranges | Separate Drop Dev Sunshine names/ranges |
| Sunshine binary | Existing managed/PATH/system discovery | Managed dev copy only |
| Sunshine configuration, keys, pairings, log | Existing release policy | Dev config tree; explicit dev log path |
| Already-running Sunshine | Existing adoption rules | Refuse unowned listener |
| Moonlight binary | Existing discovery | Managed dev native copy only |
| Moonlight preferences/pairings/cache/log | Existing release behavior | Portable working profile within drop-debug |
| Receiver cleanup | Existing release behavior | Owned child only; no image-name kill, pkill or shared Flatpak kill |
| ZeroTier files | Existing release root | Dev cache/data root |
| ZeroTier startup sweep | Existing scoped cleanup | Skipped automatically; system service may be shared with live |

Session start/accept now send the selected Sunshine base port through the existing supported API field. The
receiver can therefore use the dev host's actual port instead of the server default. No API schema, saved struct,
RON/pot format, settings allowlist or UI change was required. Desktop and BPM call the same native commands.

The dev ZeroTier service/network lifecycle is not fully isolated by its new file root. Explicit join/leave tests
still require a dev controller and the planned membership fixes. No automatic network operation was exercised.
Linux/macOS debug receiving requires a separate native Moonlight copy; automatic system/Flatpak installation is
disabled for debug. Linux/Deck compilation and runtime behavior remain unverified.

## Initial environment observations before startup

Run `scripts/shared-play-baseline.ps1` to repeat the Windows baseline without reading secrets/config files or
connecting to a database. The script reports presence/reachability, not permissions or readiness.

- Dev data folder and debug client profile exist. The R: library mapping is unavailable.
- No accepting localhost listeners were observed at 4000, 1432, 47989, 48989 or 9993.
- At the initial checkpoint the local database setup was awaiting owner confirmation, so both processes were
  stopped. The subsequent startup is recorded above.
- Drop-managed release Sunshine and the separate D: installation both report file version 2025.924.154138 and
  SHA-256 9A430082A122E8E61CB886371793B8510B339DB81CE42591A1659B13B2B25503.
- No managed Moonlight was found at the checked default locations. This does not prove no receiver exists
  elsewhere on the machine.

## Personal Remote Play prerequisite probes

Downloaded the pinned portable Moonlight 6.1.0 package from its
[official release](https://github.com/moonlight-stream/moonlight-qt/releases/tag/v6.1.0) into the ignored native
build directory. Download initially failed with sandbox DNS; the approved network download then succeeded.
No installer, driver, service, firewall rule or permanent user-profile installation was run.

Archive SHA-256: 95F4D0853A31C7FCED4B6D233DDF55EE41720963F2E2620A9CB49A21D112AED1.
Extracted executable file version: 6.1.0.0.
Executable SHA-256: D4BC3E6639B885079C3514DB6F2C2F0F8045AC5A53D24364D30E587566627686.

All archive entry destinations were checked before extraction. A `list` probe used the newly created portable
profile and the inactive dev host address 127.0.0.1:48989. It created portable profile/cache directories, then
timed out at 15 seconds and was terminated through its own process handle. Its stderr contained a Qt DPI warning;
there was no successful host/app-list response. **This probe did not pass receiver connectivity or media tests.**
Do not equate the executable's presence or portable-state creation with a working stream. Pairing, decode,
controller routing and targeted active revocation need a real isolated backend/desktop test.

The profile mechanism is based on the pinned receiver's
[startup implementation](https://github.com/moonlight-stream/moonlight-qt/blob/v6.1.0/app/main.cpp), which checks
portable.dat in the working directory before configuring QSettings. The native wrapper applies that profile to
list, pair and stream commands. Release receiver profile behavior is intentionally unchanged in this work package.

During dev setup, the separate binaries were staged into drop-debug. A bounded Sunshine-only probe reported
GameStream HTTP 200 on the dev port and initialized NVENC. The owned probe stopped afterward. The owner then
chose the Streets backend for Shared Play. These binaries and test results are for personal Remote Play.

## Verification

| Check | Result |
| --- | --- |
| Pinned Windows cargo check --all-targets | exit=0; Finished dev profile |
| drop-app streaming:: unit tests | 43 passed, exit=0; includes 8 new runtime isolation tests |
| drop-app zerotier:: unit tests | 11 passed, exit=0 |
| remote streaming_sessions:: unit test | 1 passed, exit=0; start/accept body advertises actual host port |
| Frontend stream-targets, coop-room and archipelago files | 45 passed, exit=0 |
| Read-only PowerShell baseline | Executed; observations above; no database verification claimed |
| Docs/diff whitespace | Final counts/results in tasks/current.md |

Total: 100 automated tests passed. The native builds emitted incremental-cache hard-link fallback warnings.
No full frontend typecheck was required because no frontend source/types changed. New module and remote wrapper
were formatted with the pinned rustfmt; the large existing streaming module was not broadly reformatted.

The native isolation compiles. Runtime coverage includes the signed-in dev startup, Streets transport bench,
solo Streets match, and encrypted two-receiver bench. No driver was installed, and no network membership
or firewall rule was changed.

## Next

1. Connect private Drop invitations and signed, seat-bound grants to the managed native bridge.
2. Qualify in-match reconnect, physical controllers and two-device gameplay.

Full work sequence: `docs/shared-play-implementation-plan.md`.
