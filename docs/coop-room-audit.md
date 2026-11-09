# Co-op room audit, 2026-11-08

## Conclusion

Co-op rooms currently implement a virtual LAN using ZeroTier. They cover part of the owner's goal: games that
already support LAN multiplayer, or a reachable host IP and port. They do not add multiplayer to a game that
only accepts local controllers, replace Steam/platform matchmaking, or provision dedicated game servers.

The implementation is substantial, with desktop and Big Picture host/join/browse/leave/rejoin flows, local
network orchestration, server authorization and cleanup, and a Goldberg-specific launch integration. It is
not yet demonstrated to work end to end in this audit. All 23 focused offline tests passed on Windows; no
two-device internet game, live controller, Linux or Deck session was exercised.

This is an analysis of the current local source. Both supplied live store listings were readable in the
browser and displayed `Drop v6.1.6#1d7409e`. That footer does not establish which co-op implementation is
deployed. The exact game packages, server controller readiness and deployed client build were not verified.

## What happens today

1. Every participant needs a paired Drop client on the same Drop server and usable local ZeroTier. Windows
   expects a separate ZeroTier installation/service; the Linux AppImage bundles a staged daemon and needs
   one-time adapter capability setup in Desktop Mode before Steam Deck Game Mode use.
2. The Drop server needs its ZeroTier controller URL and token configured. This audit did not read secrets
   or connect directly to any database or controller.
3. A player creates a room, optionally choosing a game. The server creates a private ZeroTier network,
   allocates a `10.242.x.0/24` subnet and authorizes that device. Drop joins the device to that network.
4. Friends join with the code or from Open rooms. Open rooms lists rooms across this Drop server. A room
   is not invite-only: the code is also returned in that list, and there is no host approval step.
5. Each player launches their own matching game installation. The room's selected game is a label; the
   room flow neither starts the game nor checks builds, mods, multiplayer support or controller assignments.
6. One player hosts inside the game. Others use the game's LAN browser or, where supported, direct connect
   with the room host's address and the game's port. The displayed Drop address contains no game port.
7. For detected Goldberg-like Steam API implementations, Drop seeds `steam_settings/custom_broadcasts.txt`
   with other room devices' addresses before launch. SSE is explicitly excluded from this integration.
   Peer-file updates help subsequent launches; they do not prove a running game reloads the file.
8. Leaving as host ends the room for everyone. Leaving as a guest removes that membership locally and asks
   the controller to revoke it. Restart recovery offers Rejoin or Leave. One room per device is intended.
   Rooms receive a fixed 24-hour expiry; cleanup occurs on create/browse/admin cleanup and the daily task.

Relevant implementation: `src-tauri/src/zerotier.rs:1991`, `main/composables/coop-room.ts:246`,
`../drop-server/server/internal/zerotier/index.ts:127`, `src-tauri/process/src/process_manager/launch.rs:1229`.

## Fit for the requested games

| Use case | What provides multiplayer | Current Drop room value | Gap |
| --- | --- | --- | --- |
| Strikers Windows port, netplay builds | Each player runs a compatible build and joins the host's room in the game | LAN Play can supply a reachable overlay address for a direct join | Verify the packaged build and complete a real Drop room match |
| Game with LAN/direct-IP multiplayer | Each player runs the game; it sends its own game traffic over ZeroTier | This is the intended room use case | Per-game compatibility and real device validation |
| How to Fish, ordinary online co-op | The game's own online session/lobby system | Optional only if the particular build supports an applicable LAN transport | Exact installed build and multiplayer transport remain unverified |
| How to Fish, community dedicated server | DriftwoodServer plus the required player join integration | Could carry IP traffic if server and players join the same overlay and the server binds correctly | Drop does not deploy, start, configure, back up or manage this server |
| Other dedicated-server games | Each game's server process and native client protocol | Can provide network reachability when the actual game server is on the overlay | A game-server machine is not automatically connected just because drop-server runs the network controller |

The owner's supplied Strikers listing is
[Super Mario Strikers](https://drop.canpop.synology.me/store/089df5e0-eb42-41bf-a15a-c7e137790355),
described by the owner as the Windows recomp. The listing evidence does not identify the packaged build.
On Nov 9 the owner reported [v2.0.0](https://github.com/new-coke/strikers/releases/tag/v2.0.0) adds netplay.
The upstream [v1.9.9 release notes](https://github.com/new-coke/strikers/releases/tag/v1.9.9) already
document LAN room discovery, join by address, and internet play through ZeroTier or UDP port forwarding.
The v2.0.0 release body could not be retrieved. Confirm the installed build and its protocol before labeling
it LAN and Online or using it as the first Drop LAN room test. Couch play is a separate capability.
There is also a separate [StrikersRecomp project](https://github.com/aharonahdoot/StrikersRecomp); these should
not be conflated. Dolphin Netplay is an alternative for an emulated copy and is not an integration supplied by
Drop rooms for the native Windows executable.

The supplied [How to Fish listing](https://drop.canpop.synology.me/store/f2f4f113-16a4-4f9b-a224-b4f793b8fea1)
matches the game whose [Steam listing](https://store.steampowered.com/app/4001890/How_to_Fish/) advertises online
co-op. [DriftwoodServer](https://github.com/HumanGenome/DriftwoodServer) is a third-party Windows dedicated
server, not a server shipped with the game. The author's [player integration](https://github.com/HumanGenome/Driftwood)
requires DriftwoodConnect; stock clients cannot simply enter an IP and join that server. Compatibility with
the owner's Drop package has not been established. No game or third-party software was installed or modified.

## Why existing Remote Play does not complete the local-controller case

Drop already integrates Sunshine and Moonlight for playing from another device. The server validates that a
target device belongs to the requesting user (`../drop-server/server/api/v1/client/streaming/request.post.ts:39`)
and refuses another user's connection to the session (`connect.post.ts:44`). The receiver UI is in Big Picture;
the desktop game page does not supply the equivalent receiver flow.

There is no friend room membership to streaming permission bridge, no room-based controller slot assignment,
and no room overlay address selection in the stream host's current IP discovery
(`src-tauri/src/streaming.rs:3221`). That code selects the local interface used to reach a public address.
Joining a co-op room does not replace the stream address with the ZeroTier address.

The existing stream lifecycle is also unsuitable to reuse unchanged: ending a receiver session or repeated
heartbeat failures can kill the host game (`src-tauri/src/streaming.rs:3385`). A friend leaving a shared local
match should release that friend's input and stream while allowing the host and remaining players to continue.
Sunshine/Moonlight are a possible foundation, but their controller behavior and simultaneous receiver support
must be validated against the bundled versions before choosing an implementation.

## Confirmed issues and reliability gaps

| Priority | Evidence | Consequence | Follow-up |
| --- | --- | --- | --- |
| High | `../drop-server/server/internal/zerotier/index.ts:448` accepts any stored member, including status Left | A departed device can continue fetching room metadata and peer overlay IPs. This does not itself prove successful game traffic after revocation | Require current authorized membership and cover read-after-leave |
| High | `../drop-server/server/internal/zerotier/index.ts:534` logs failed revocation but marks Left; `:551` deletes the DB room even if controller deletion fails | Cleanup can lose its durable retry record while controller authorization/network remains. Local cooperative cleanup is not a substitute for revocation | Retain pending cleanup state and retry/reconcile before discarding controller identifiers |
| Medium | `src-tauri/src/zerotier.rs:1010` treats network OK without an address after 60 seconds as success | A room can become active without a usable local overlay IPv4 | Distinguish joining, address pending and usable; show a concrete recovery action |
| Medium | `main/composables/coop-room.ts:232` logs non-404 member refresh failures only to the console | The visible roster/address can stay stale without an error or Retry | Expose refresh failure and last successful refresh on both surfaces |
| Medium | Server `index.ts:503` returns every stored member; desktop `main/pages/multiplayer.vue:173` and BPM `main/pages/bigpicture/multiplayer.vue:185` render all of them | Players who left remain under In this room; authorization is also not an online heartbeat | Filter Left members and distinguish membership from connectivity |
| Medium | `src-tauri/remote/src/goldberg/config.rs:105` only logs failed peer-file writes; `src-tauri/remote/src/coop.rs` records normalized peers as written | Discovery preparation can fail silently, and an unchanged peer list need not trigger another write | Return a result, update successful-write bookkeeping only on success, show launch diagnostics |
| Product | Room `gameId` is optional metadata and has no launch/compatibility contract | Selecting a local-only game misleadingly looks like enough preparation for internet multiplayer | Show supported connection method and actionable setup for each game |

Further limits: membership has no online presence heartbeat or peer reachability test; polling room details
does not itself enforce expiry, so an expired room can remain until a reaper runs; there is no host migration,
game-port field, version agreement check, or managed dedicated-server lifecycle. Controller-assigned IPs are
configuration evidence, not proof that game packets traverse the internet successfully.

Several comments call ZeroTier an L3 overlay that drops broadcasts. That is too broad:
[ZeroTier describes an Ethernet virtualization layer](https://docs.zerotier.com/protocol/), and room creation
sets `enableBroadcast: true`. Retain the explicit Goldberg peer path where useful, but diagnose actual interface
selection, firewall and game behavior rather than assuming all broadcast traffic is inherently unsupported.

## Checks completed and their limits

- `node --test tests/coop-room.test.ts`, from `main`: **6 passed, exit=0**. Covers code handling, recovery
  offer decisions and platform wording. Does not exercise Nuxt state, Tauri invokes or a real room.
- `cargo +nightly-2026-04-20 test -p remote coop:: --lib`, from `src-tauri`: **6 passed, exit=0**. Covers
  peer-list bookkeeping. Does not validate filesystem write failures or an actual game's discovery behavior.
- `cargo +nightly-2026-04-20 test -p drop-app zerotier:: --lib`: **11 passed, exit=0**. Covers status
  classification, network sweep selection, lifecycle guard bookkeeping, Linux setup helpers and messages.
  Does not start a daemon or connect two nodes. Compiler emitted incremental-cache hard-link fallback warnings.
- Read client orchestration, server routes/managers/controller, schema, desktop/BPM controls and streaming auth
  and lifecycle. Server behavior was source-reviewed only; no new test runner was introduced.
- Read both actual store listings through the browser. Automatic approval review rejected the attempted admin
  detail inspection as private administrative access. That route was not retried or accessed indirectly.
- A non-mutating local readiness probe found `C:\ProgramData\ZeroTier\One` present but not the executable in
  the two checked default Program Files locations. Service Control Manager access was denied. These observations
  are inconclusive: they do not establish whether ZeroTier is installed, running or reachable by the live client.
- No room was created/joined/deleted, no service started/stopped, no game launched and no network/firewall changed.
  No live database access, migration, commit, push, deployment or release. No runtime source changes.

**Compiles in the focused Windows test builds, untested on device.** No full application build/typecheck was
needed for this documentation-only audit. Live deployment parity, Linux/Deck behavior and gameplay remain open.

## Recommended direction and acceptance plan

Keep one Co-op Rooms entry on desktop and Big Picture. The game's capabilities determine which mode to use.

1. **LAN session:** retain and repair the current virtual-LAN implementation. Each player runs the game.
   Use a confirmed netplay build of Strikers as the first acceptance candidate.
2. **Local multiplayer with remote friends:** one host runs the game and shares video/audio with remote
   controller slots. Use the Windows Streets preview and keep per-guest disconnect independent of game lifetime.
3. **Archipelago:** retain the multiworld setup, YAML collection and connection flow.
4. **Native online or dedicated server:** use the game's own online route, or a game-specific server profile.
   A profile needs the actual server software, address/port and player requirements. Network transport is only
   one part of that flow. For How to Fish, test normal co-op first, then evaluate Driftwood separately if an
   always-on world is wanted.

Before presenting LAN sessions as working, use two accounts/devices on different internet connections, first
Windows/Windows, then Windows/Deck. Confirm address assignment, actual game connection, both launch orders,
late joins, guest leave, host end, restart/rejoin, a disabled/unreachable controller, failed cleanup and
expiry. Verify a Left device cannot read the room. Check desktop and controller-only Big Picture behavior.
Keep firewall policy scoped to the actual game/transport requirements; successful room creation is not the
acceptance criterion. The criterion is two players completing a real game session and recovering cleanly.

For shared streaming, confirm that each friend's controller occupies a separate local slot, input can be
revoked, a guest disconnect does not close the host's game, and the chosen stream address works across the
internet. Measure latency on the game being streamed before calling the experience ready. For a dedicated server, test
the real server host's overlay membership and game port, version compatibility, saves and restart behavior.
