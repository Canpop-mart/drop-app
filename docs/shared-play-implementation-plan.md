# Shared Play implementation plan

Date: 2026-11-08. Status: proposed implementation sequence, researched against current local source.

The owner requested the whole implementation plan, including research, cleanup, UI, tests and rollout.
This document authorizes no deployment, database operation, driver installation or game-package replacement.
The owner authorized dev implementation and selected the Monopoly Streets approach for Shared Play.
On Nov 9 the owner asked for one Co-op Rooms screen with LAN Play, Shared Play and Archipelago, and
for game compatibility to be filled in gradually. This supersedes the standalone Addons entry and
per-user addon enrollment described in the earlier proposal below.
The local dev server and signed-in debug app have started. Windows loopback tests verified the Streets
transport and separate controller input during a real match. Mutual TLS over TCP is the baseline for the
first Drop integration. Routing and stream quality across networks still need testing.
Current evidence/checkpoint: `docs/shared-play-dev-baseline.md`.

## Co-op Rooms foundation

- Keep a single player entry on desktop and Big Picture. Treat the room type as the way to connect.
  Preserve separate authorization, transport, lifecycle and recovery for LAN, Shared Play and Archipelago.
  List native online as a game capability and use the game's existing online flow.
- Curate the capability list for the actual Drop package. Games can have several modes. An empty list means
  not yet reviewed. Offline only is an explicit single-player classification. Couch multiplayer describes
  local input; Shared Play availability also depends on the current device, host backend and supported build.
  Review the label when a package changes networking, controller support or an Archipelago integration.
- Qualify one known LAN title, Streets and one Archipelago multiworld on dev before broadening coverage.
  Check versions, platforms, joins, restart recovery, host closure, guest departure, and controller focus.
  Keep guest authorization, cleanup retries and backend availability visible by mode. LAN guest deauthorization
  on controller failure and Archipelago shared-network isolation still need qualification.
- Qualify Shared Play separately on two devices and across networks before offering it generally. Add a
  reusable capture/controller backend only after an agreed compatibility target. Record compatibility as
  games are tested rather than advertising support from catalog labels alone.

## 1. Product outcome and scope

Offer **Shared Play** in Co-op Rooms. One host runs a local-multiplayer game; authenticated
friends receive its picture/audio and control separate local player seats. Guests need the compatible receiver,
not the game. The host keeps the installation and saves. Target normal PC games, native ports, recomps and
emulators through a general backend, with integrated runtime adapters where they improve capture or input.

The Co-op Rooms screen presents three modes on desktop and Big Picture. The catalog describes native online play too.

| Method | Participant requirements | Implementation |
| --- | --- | --- |
| Shared Play | Game on host; receiver and controller on guests | Capture, streaming and separate local controller seats |
| LAN session | Compatible installation on every player device | Existing room/ZeroTier path, repaired and accurately labeled |
| Archipelago | An Archipelago-compatible game and a configured multiworld | Existing YAML, session and connect workflow |
| Native online (catalog) | Whatever the game's online implementation requires | Per-game instructions or supported launch integration |

Shared Play is controller-first, initially Windows host and Windows receiver. Prove one guest before expanding
to host plus three guests; the actual game can impose a lower local-player limit. Then qualify Windows host to
Steam Deck/Linux receiver. Linux/Deck hosting is a later implementation milestone with its own capture/input
validation. Do not imply browser, mobile or macOS receivers from the word streaming.

Voice chat, spectators, keyboard/mouse sharing, host migration, cross-server federation, dedicated-server
provisioning, private per-player screens and more than four local controller seats are outside the first release.
The UI does not advertise them. Retain native game netplay when it is the better supported method.

## 2. Evidence and research already completed

Local references: `docs/coop-room-audit.md`, `docs/map/multiplayer.md`, `docs/map/streaming.md`,
`docs/map/addons.md`, `docs/map/big-picture.md`, `docs/map/local-db-settings.md`, and the server multiplayer,
addon and Prisma maps. The external handoff is
[DROP-MULTIPLAYER-HANDOFF.md](<C:/Users/Marts_PC/Documents/Recomp Zone/Tools/Documentation/DROP-MULTIPLAYER-HANDOFF.md>).
Its copyable implementation request is reference material, not extra authorization.

| Finding | Evidence and implication |
| --- | --- |
| Streets has useful capture/input integration | Read the Host/Client API, ReXGlue bridge and recorded actual-game probe. It reports one loopback guest, 300 decoded 1280x720 frames, nonzero audio and remote button transitions. No completed human internet match was established. |
| Streets is a prototype backend | Its handshake carries protocol version, name and desired seat, not Drop session authorization. Seats are not account-bound. Current stream target is 30 fps; the source bridge is ReXGlue-specific. |
| Drop already has room orchestration | Host/join/browse/leave/rejoin and both UI surfaces exist. The earlier audit ran 23 focused offline tests; those results are historical and were not repeated for this planning task. |
| Existing personal streaming has incompatible ownership/lifetime | Same-user auth, Desktop capture, address discovery unrelated to the room overlay, and guest/heartbeat termination paths that can kill the host game. Keep this behavior isolated from friend sessions. |
| Addons do not currently execute native helpers | The existing contract covers external-service sign-in/membership and NCAA save actions. A new built-in capability and managed native engine lifecycle are required. |
| No reusable friend-invite flow was identified | A native request-decision notification poller exists, but it deliberately handles that notification family only. Add a shared-play invitation consumer without routing invitations through request-decision logic. |

Upstream research, checked on the document date. The Sunshine/Moonlight findings apply to personal Remote Play:

- Drop pins Sunshine **2025.924.154138** and Windows Moonlight **6.1.0**. Linux currently installs Moonlight through
  Flatpak, so record its actual runtime version as well. These are source pins, not installed-version verification.
- Correction to the earlier assessment: Drop generates `channels = 1`, but the pinned Sunshine
  [configuration parser](https://github.com/LizardByte/Sunshine/blob/v2025.924.154138/src/config.cpp) and
  [configuration documentation](https://github.com/LizardByte/Sunshine/blob/v2025.924.154138/docs/configuration.md)
  contain no such option. Treat it as suspect/obsolete configuration, not proof of a one-client capacity limit.
- The pinned backend's own [UI text](https://github.com/LizardByte/Sunshine/blob/v2025.924.154138/src_assets/common/assets/web/public/assets/locale/en.json)
  says individually unpairing a client does not end its active connection. Its
  [unpair-all implementation](https://github.com/LizardByte/Sunshine/blob/v2025.924.154138/src/confighttp.cpp)
  terminates the application. Therefore pairing removal alone cannot satisfy independent guest revocation.
- The pinned [input implementation](https://github.com/LizardByte/Sunshine/blob/v2025.924.154138/src/input.cpp)
  has controller allocation logic. That is not proof of stable Drop-assigned seats alongside physical controllers.
- Current upstream [Windows driver guidance](https://docs.lizardbyte.dev/projects/sunshine/latest/md_docs_2troubleshooting.html)
  describes an optional paid Virtual HID Driver and an end-of-life ViGEmBus alternative. Assess exact-version
  support, maintenance and installation requirements before choosing a driver or upgrading the existing pin.
- Windows supports [window/display capture](https://learn.microsoft.com/en-us/windows/apps/develop/media-authoring-processing/screen-capture)
  and [process-tree audio capture](https://learn.microsoft.com/en-us/samples/microsoft/windows-classic-samples/applicationloopbackaudio-sample/).
  The latter sample requires Windows build 20348 or later. Probe real OS/backend support; ordinary older Windows
  10 installations cannot be assumed to offer it.
- [ZeroTier](https://docs.zerotier.com/protocol/) supplies virtual Ethernet and encrypted network connectivity,
  with direct or relayed paths. It does not implement media or input. Shared Play can use it as an optional route.

These are primary source findings. No source inspection substitutes for the backend and device tests below.

## 3. Architecture to build

```mermaid
flowchart LR
    H[Host Drop client] <-->|Accounts, invitations, grants, state| S[Drop server]
    G[Guest Drop client] <-->|Accounts, invitations, grants, state| S
    H <-->|Local authenticated IPC| E[Shared Play engine]
    G <-->|Local authenticated IPC| R[Receiver engine]
    E <-->|Media and controller transport| R
    E <-->|Capture and input| A[External backend or integrated runtime adapter]
    A <--> GAME[Host game]
```

The ordinary Drop server handles coordination, not video/audio forwarding. A media relay, if needed, is a
separate service compatible with the selected backend. An overlay route and media engine are separate choices.

### 3.1 Native optional addon

Add a small built-in feature catalog with a stable Shared Play capability ID, server enablement and per-user
opt-in. Merge those entries with external-service addons in the existing Addons shop on both surfaces. Preserve
the service addon API and NCAA membership/save behavior.

Use an additive server preference model for built-in features rather than manufacturing callback URLs, secrets
or save adapters to make Shared Play resemble an external service. Distinguish **enabled for this account**,
**components installed on this device**, **host/receiver ready**, and **permission for this session**. Any false
condition has a specific state/action. Opt-in never grants access to another person's game.

Disabling Shared Play prevents new sessions and revokes that user's active guest/host grants. Host disable stops
sharing, with a visible confirmation when active; it does not kill the game. Removing engine files is a separate
device action and must preserve components still used by personal Remote Play. A server-wide disable revokes all
shared-play leases without changing normal Remote Play or LAN/Archipelago access.

### 3.2 Versioned engine boundary

Start with a helper process supervised by Tauri; use a versioned local protocol rather than frontend access to
native capture, driver or engine administration. Keep the implementation in the client repo initially, with a
documented boundary suitable for later extraction. Choose its implementation language after backend selection.

Proposed contract:

| Operation | Required behavior |
| --- | --- |
| Describe / Probe | Protocol range, backend/version, capture scopes, codecs, input capabilities, receiver/host readiness and actionable failure |
| PrepareHost | Explicit game process/window, audio scope, slot budget and settings; no guest receives output yet |
| AdmitGuest | Validated short-lived grant, device key identity, participant ID, assigned seat and permission epoch |
| ConnectReceiver | Validated host identity, compatible backend/protocol and approved connection candidates |
| SuspendInput / ResumeInput | Host-directed per-participant permission; clear held controls immediately on suspend |
| RemoveGuest | Stop its media/input, neutralize its pad, invalidate resume permission; preserve others |
| StopSharing | Revoke everyone and clean engine-owned resources; keep game running by default |
| Events | Monotonic sequence, correlated session/participant, readiness, actual seat, path, measurements and structured failure |

Use user-restricted named pipes on Windows and a user-restricted local socket on Linux; bind each spawned helper
to an unpredictable launch secret. Do not expose unauthenticated local HTTP control. Never place session grants
or admin credentials in process arguments, URLs or logs. Bound messages/queues and reject unknown required
protocol features. A stale helper must not keep injecting input after its owner exits.

The engine advertises capabilities honestly. Integrated Streets capture is an adapter; external window capture
and virtual controllers provide broad coverage. Both need the same participant/lifecycle contract. A helper
process is the interface boundary, not a license or distribution exemption.

### 3.3 Session state and authorization

Create a separate shared-play model; do not give friends ownership of personal `StreamingSession` records.
Keep legacy rooms usable for older clients. Proposed server entities, names finalized during schema work:

| Entity | Key data/invariants |
| --- | --- |
| BuiltinFeaturePreference | User + capability unique; explicit opt-in |
| SharedPlaySession | Host account/device, game/build/profile, engine contract, capture declaration, phase, revision, lease and ended reason |
| SharedPlayParticipant | Account + device binding, role, seat reservation, state, permission epoch, last connection/heartbeat |
| SharedPlayInvitation | Intended account or host-approved request, expiry, opaque lookup handle, accepted/declined/revoked state |
| SharedPlayGrant | One-use identifier hash, participant/host device, session generation, capabilities and expiry; no reusable plaintext bearer secret persisted |
| NetworkCleanupJob | Controller/network/member identifiers and retry state retained until revocation/deletion succeeds |
| GameSharedPlayProfile | Game/build/platform/backend compatibility, capture/input needs, max local seats and verification evidence |

Enforce a unique active host reservation per device and a unique reserved seat within a session. Use transactions
and constraints so simultaneous admissions, repeated requests, expiry and host cancellation cannot double-assign
controllers. Invitation acceptance, host approval, seat reservation and engine connection are distinct states.

Suggested session phases: Preparing, Lobby, Starting, Playing, Recovering, Ending, Ended, Failed. Participant
phases: Invited, Requested, Admitted, Connecting, Connected, Reconnecting, Left, Kicked. Publish a transition table
with actor/expected revision/idempotency key for each mutation before implementing routes. Derive online status
from live leases, not historical membership rows. A poll failure preserves the last snapshot but marks it stale.

Every authenticated operation rechecks enabled account, server capability, ownership/current membership and
device binding. A join code only locates a request; it does not authorize media or input. Private invitations
have no public room-list endpoint. V1 supports selected accounts on the same Drop server and a code/request plus
host acceptance; a global friendship graph is not a prerequisite.

Bind each short-lived admission to its session, authenticated host and guest devices, certificate and reserved
seat. The Windows preview uses an online claim through the authenticated Drop client API, where the server
checks the latest authorization and consumes the claim in one transaction. The host checks the guest's TLS
certificate before claiming and opens the game connection after the server accepts. Runtime revocation
cuts active media and input. Store invitation and admission metadata only.

For the first Streets integration, have each Drop device generate a short-lived key and certificate for the
session. The authenticated client API registers only public certificates and binds them to the device and
session. The accepted invitation returns the reserved seat and host certificate. The guest verifies the
host certificate from Drop, and the host matches the guest certificate presented in mutual TLS before
opening the game connection. Keep the existing Drop API credential separate from transport credentials.
The host's engine consumes the admission atomically for that participant. The adapter enforces the reserved
seat when opening the game connection and checks that Streets assigned it. On removal, the host invalidates
the pending admission and closes both connections so the game clears held input. A reconnect in the preview
requires a new invitation. Automatic reconnect with a reserved seat is a later qualification step.

Initial engineering defaults to validate: 60-second admission grants; 10-second coordination heartbeat;
30-second renewable authorization lease; 120-second same-device reconnect seat reservation. A missed coordination
lease stops guest access while the host game continues locally. The Windows bridge drops an individual
stream after 500 ms without a valid controller update, so Streets releases that seat's held buttons.
Keyframe requests do not extend the input deadline. An isolated loopback stall test measured a held
button clearing in 481 ms. The reconnect reservation remains a proposed limit.

Proposed authenticated client route families, finalized in SP-02 (mutations accept idempotency/revision data):

| Route family | Who may use it and what it does |
| --- | --- |
| Feature catalog/preferences | Current account/device only; return negotiated built-in capabilities and set that account's opt-in |
| Shared-play session create/get/end | Host creates/ends; only current authorized participants read private state; ended state exposes no reusable connection details |
| Invite create/cancel and inbox accept/decline | Host manages its invitations; only the intended recipient reads/responds |
| Code request and host admit/reject | Authenticated requester locates a session with an opaque code; host admission is still required |
| Seat reserve/change and participant remove | Host-authorized atomic changes; no client-selected seat silently overrides another reservation |
| Grant issue/consume/revoke | Issue only for an admitted compatible device; validate one-use/device proof and current permission epoch; re-admission needed after revoke |
| Connection candidates and engine events | Bound to current session/participant; validate addresses/ports and bound event bodies; no arbitrary server-side URL probing |
| Host/guest heartbeat, leave and recover | Device updates its own lease or leaves; host loss triggers sharing teardown/recovery; late heartbeats cannot resurrect ended sessions |
| Admin status/terminate/cleanup | Appropriate admin scopes; expose metadata/reasons only, never grants or engine admin secrets |

Do not extend existing personal streaming routes to accept arbitrary users. Add scoped ACL descriptions and native
client auth support for new routes; reject disabled users, wrong devices and old protocol versions explicitly.
Rate-limit session creation, invitation/code attempts and grant requests, cap pending invitations, and implement
cancel/expiry for abandoned requests. Use a share-code handle with appropriate entropy instead of the old public
six-character LAN code as an authorization secret. Invitation inbox polling can provide the first delivery;
typed push notifications are an optimization with versioned event cursors and a reconnect snapshot.

### 3.4 Capture, input, launch and save policy

- Default to the selected game's window and process-tree audio where supported. Explicit desktop/system-audio
  sharing must accurately identify the broader scope and require host choice. Never silently fall back to it.
- Window close/replacement/minimize, fullscreen transitions, focus loss and protected capture have defined states.
  A lost capture target yields paused/blank output, not a different window. OS-specific limits stay visible.
- Controller-only guest permission by default. Reject keyboard/mouse/desktop-control packets, not just UI actions.
  Suspend remote input while the host is using another application or the selected source is unavailable.
- Seat identity belongs to the admitted account/device; reconnect does not steal the lowest free seat. Preserve
  host-local input and reserve virtual pads where games bind them at startup. Verify actual in-game player order,
  not only a nominal virtual-controller index. No assumption that all runtimes handle hot-plugging.
- Launch once on the host through the normal game lifecycle. Use normal save-conflict handling; the existing
  personal-streaming boolean skips/defer conflicts and cannot simply be reused for shared play.
- Guests neither download the game nor receive the host's save through the streaming path. Host playtime and
  achievements follow normal host rules, including incognito. Do not award guest achievements or game ownership
  from controller participation. Guest activity credit is separate future work.
- Stop sharing, remove guest, quit receiver, quit host app and close game are separate operations. Stop sharing
  leaves the game running. Closing the game ends sharing through its normal exit/save flow. Never copy the
  existing personal Remote Play receiver-disconnect-to-game-kill policy into friend sessions.
- If personal hosting and Shared Play compete for capture or input resources, show the conflict and offer to
  finish the current session. Scope engine commands and cleanup to resources owned by that session.

## 4. Streets backend and qualification gates

Use the Streets model for Shared Play. One game runs on the host. A native receiver plays its picture and audio
and sends controller state back to its assigned seat. The first host adapter is the Streets/ReXGlue bridge.
Drop owns invitation, admission, launch, and session lifetime. Sunshine and Moonlight belong to personal Remote
Play, which has its own setup and lifecycle.

| Stage | What to prove | State |
| --- | --- | --- |
| Streets transport bench | Synthetic encode/decode, audio, controller state, seats and disconnects over loopback | Source-built test passed on Windows. See the dev baseline. |
| Streets integrated host and receiver | Isolated saves, real local multiplayer, capture scope, independent guest input and game lifetime | Separate seat input verified during a local match. The host stayed up after receiver exit in a separate run. SP-06 still needs two-account gameplay. |
| Secured Streets-style engine | Account-bound admission, encrypted media and input, stable seats, targeted active removal, independent receivers and bounded latency | The Windows dev preview implements mutual TLS over TCP, authenticated claims, seat enforcement and managed lifetimes. End-to-end device qualification is pending. |
| External game adapter | Per-window picture, per-game audio, virtual controller assignment and a title without a source hook | SP-07 after Streets integration |

Keep the unauthenticated Streets wire protocol on loopback during Drop bench work. Before an internet test,
validate a short-lived Drop grant and the endpoint identity before any media or controller access. A removed
guest must lose view and control while the host game and other guests continue. Validate that host and guest
controllers retain their seats and that only the selected game picture and audio are shared.

SP-01's multiple-receiver exercise is an isolated feasibility bench, not full four-person gameplay certification.
The first human internet delivery still starts with one guest in SP-06; SP-08 supplies sustained group evidence.

Keep software H.264 and PCM on the first TLS-over-TCP integration to preserve the verified game and receiver
path. Use an existing native TLS library such as [rustls](https://rustls.dev/docs/rustls/index.html) for the
managed engine. Measure frame stalls under loss and the supported network paths before committing to TCP for
release. [WebRTC](https://www.w3.org/TR/webrtc/) remains a research candidate if those measurements warrant
another transport. Assess native Windows and Linux support, encryption, NAT traversal, hardware paths,
license/dependency footprint and testability. Record the upstream base, patches and update owner for any fork.

Connectivity proof includes same LAN, two residential networks, double NAT/CGNAT, UDP restriction and degraded
links. Use reachable direct candidates where possible and the repaired ZeroTier path as an optional fallback.
Report the actual path and whether it is relayed. Choose relay support with the selected media transport.
Public release either includes a tested supported fallback or clearly declares
the unsupported network cases; do not advertise universal internet connectivity from one successful home test.

Driver/capture research must produce a supported-OS table and controller deployment choice, including upkeep,
installation/UAC/reboot needs, redistribution notices and any per-device cost. No silent paid dependency or
unapproved machine-wide driver installation. Inventory the prototype's GPL and all third-party components before
extracting/distributing the helper; keep source/notice/build provenance with the selected package.

## 5. User interface and old-code disposition

All controls below are proposed, not existing button names. Final strings need an inventory with file:line when
implemented; use plain wording without em-dashes. The same essential actions ship on desktop and Big Picture.

| Surface | Planned change |
| --- | --- |
| Addons shop | Shared Play card with enablement, host/receiver readiness, required downloads, supported platforms, setup/repair and disable action; retain service addon cards |
| Game page | One Multiplayer action showing supported methods, host requirements and experimental/verified profile status; preserve ordinary Play and personal device streaming |
| Multiplayer hub | Shared Play invitations/requests and active session, plus explicitly labeled LAN sessions and existing Archipelago destination |
| Host lobby | Exact selected game/build, capture/audio scope preview, host seat, invited/admitted players, assigned seats, controller test, launch and visible failure/retry |
| Guest join | Signed-in host/game identity, invitation state, receiver/controller check and Join; no game-install requirement or automatic add-to-library |
| Active session | Host sees connected/reconnecting players, actual input seats, suspend/remove guest and Stop sharing; guests see connection/leave/reconnect status |
| Settings | Shared Play quality/input/network preferences and installed component state; personal Remote Play remains identifiable and separately managed |
| Admin | Capability enablement, active session metadata and cleanup failures, with terminate/revoke actions; no viewing game content or exposing credentials |

Prefer inline focusable rows for admission, removal and setup choices. Register all BPM actions, resolve handlers
by current participant identity and restore focus by key when rosters change. Any unavoidable modal/OSK acquires
the input lock and releases it on close and unmount. Preserve all ten themes and existing purple palette.
Receiver controls must not leak controller presses into the underlying Drop page; the same applies while a guest
opens session controls. Define a supported controller exit chord that is consumed locally and tested on Deck.

Gamepad runtime controls while a game is foreground require proof. Start with a visible host status surface and
a tested global/controller return path; do not advertise an in-game overlay until its capture/focus/OS behavior
works. A host should not need to reveal the desktop to manage a guest in a game-only stream.

| Existing code/UI | Action and removal condition |
| --- | --- |
| Desktop and BPM multiplayer pages, coop composable/plugin/toast | Reuse the entry points. Keep LAN state separate from new shared-play state; replace the generic co-op explanation with method-specific instructions. Remove redundant cards/toasts only once callers/routes migrate and both surfaces pass. |
| Existing open-room browse list | Retain for LAN with explicit server-wide visibility. Never reuse it as private Shared Play discovery. |
| ZeroTier lifecycle and Goldberg peer seeding | Repair, then reuse for LAN and optional shared-play networking. Retain Archipelago's shared dependency and user-owned networks. |
| Personal stream routes/model and Play on device flow | Preserve same-user authorization, existing semantics and the separately managed personal streaming components. |
| Monolithic streaming Rust module | Keep personal streaming engine code here. Share backend-agnostic process supervision or staging primitives only when both features use them. |
| Legacy Desktop app/config/PIN setup | Retain for personal Remote Play. Shared Play uses isolated configuration, transient guest state and explicit capture policy. Remove transient friend pairing/state on session end. |
| BpmStreamButton.vue and BpmPlayDropdown.vue | Current search found no references outside the components. Recheck Nuxt component auto-import names, dynamic strings and templates before deletion; remove only with verified replacement coverage and a passing build/typecheck. |
| Developer settings claims that streaming is dev-only | Correct stale copy in the UI consolidation task after checking actual gating. |
| Streets standalone launcher/lobby/DHT/UPnP/installer | Keep the diagnostic harness and original source/provenance. Drop flow uses Drop invitations, launches and component management; do not ship a duplicate public lobby or disc installer inside the addon. |
| Streets capture/input/media implementation | Adapt selected pieces under a versioned bridge, with reproducible source and licenses. No mass game-package rewriting. |
| Obsolete commands/settings/tests | Remove only after a call-site inventory, explicit compatibility decision and replacement tests. Saved settings are deprecated/read safely before later removal; never delete fields in pot install/mod-ledger formats. |

Existing routes and imports remain until the new flow has acceptance evidence. This is cleanup attached to a
specific replacement, not permission to remove unrelated optional features or rewrite the addon system wholesale.

## 6. LAN repairs required for reuse

Address these as their own change set, with desktop/BPM regressions:

1. Require current Authorized membership for room reads and peer addresses; former members lose access.
2. Record durable controller cleanup work before marking revocation complete or deleting the final identifiers.
   Retry with backoff and reconcile after restart. Preserve failures visibly in admin diagnostics.
3. Distinguish network authorization, address assignment, port reachability and game connection. A no-IP timeout
   cannot become usable/Ready. Add a safe retry without destroying a host's room on a failed resume.
4. Filter Left entries from the active roster, distinguish presence from membership, expose poll errors and the
   last successful refresh, and prevent overlapping or late polls from corrupting state after account/room switch.
5. Return peer-file write results; record successful writes only after disk success and retry failed writes.
   Preserve ordinary launch behavior if discovery preparation fails, but surface what co-op preparation failed.
6. Enforce expired-room behavior in authorization/detail reads, not only a periodic reaper. Keep cleanup retries
   durable. Clarify or renew TTL deliberately; do not silently turn ephemeral rooms into persistent game servers.
7. Correct blanket comments that ZeroTier drops all broadcasts; diagnose interface/firewall and game behavior.
8. Share network ownership/refcount logic across LAN, Shared Play and Archipelago so ending one cannot remove
   another's active network or stop a daemon that is still in use. Leave unrelated user ZeroTier networks alone.

Reusing room UI does not require reusing room security semantics. Private shared-play approval/grants use the new
session model; an existing LAN room code or authorization flag alone cannot issue a shared-play grant.

## 7. Implementation work packages and dependencies

Each row is a reviewable work package, split further when it crosses more than one major subsystem. Preserve
unrelated working-tree changes; leave all changes uncommitted. No new chat, subagent or separate repo is required.

| ID | Work | Deliverable / exit criterion | Depends on |
| --- | --- | --- | --- |
| SP-00 | Baseline and provenance | Record local/deployed app/server, actual engine versions, selected Streets/Strikers builds, current personal Remote Play/LAN behavior and prototype binary hashes. Identify unavailable devices without claiming passes. | Plan review |
| SP-01 | Streets proof and transport research | Reproduce the transport bench, run the isolated game and receiver, select a secure internet transport and record limitations. Research external controller drivers for SP-07. | SP-00 |
| SP-02 | Contracts and threat/lifecycle design | Engine schema, session state table, API DTOs, grant/device proof, lease/revocation behavior, resource ownership and privacy/launch policy. Model fake-engine fixtures before native integration. | SP-01 |
| SP-03 | LAN correctness and cleanup | Implement section 6 repairs with regression evidence; append durable cleanup schema/migration when required. Existing LAN/AP behavior preserved. | SP-00; SP-02 for shared network ownership |
| SP-04 | Server feature/session foundation | Built-in catalog/preferences, additive session/participant/invitation/grant/profile models, handwritten migration, authenticated routes, seat races, leases/reaper and cleanup diagnostics. | SP-02 |
| SP-05 | Managed engine and receiver | Tauri supervisor/IPC, pinned component manifests, readiness/repair, isolated backend config, fake-backend contract tests, real capture/media/input adapter and targeted removal. | SP-01, SP-02 |
| SP-06 | Minimal two-account Streets path | Thin host/invite/admit/join/start/leave controls on both surfaces, actual game launch, one remote friend on another network, safe saves and independent disconnect. Record gameplay and timing. | SP-04, SP-05; SP-03 if overlay used |
| SP-07 | General external backend and profiles | Prove an unmodified non-ReXGlue game or exact Strikers port, mapping/capture profile and experimental/verified status. No special source hook in this acceptance game. | SP-06 |
| SP-08 | Four-player and recovery qualification | Host + three guests, concurrent joins/reconnects, one removed guest, controller stability, resource/quality adaptation, all failure scenarios below. | SP-07 |
| SP-09 | Complete UX/addon integration and cleanup | Shop/setup/settings/hub/game page/admin on both surfaces, invite notification routing, controller navigation, obsolete UI removal and old-path regressions. | Thin UI in SP-06; full SP-08 behavior |
| SP-10 | Windows host to Deck/Linux receiver | Qualify hardware decode, controller mapping, Flatpak/receiver version, Game Mode exit/reconnect and optional overlay setup; publish only tested combinations. | SP-08, SP-09 |
| SP-11 | Packaging, migration rehearsal and private beta | Reproducible builds/hashes/notices, owner-run dev DB migration and HTTP smoke, server-first staged rollout, compatible clients and rollback drill. | SP-03 through SP-10 for promised scope |
| SP-12 | Release and later hosting support | Owner release after matrix passes; qualify Linux/Deck hosting and remaining profiles separately. Backend relay service only after capacity/operations proof. | SP-11 plus actual acceptance |

SP-03 can advance while the backend experiment is pending. Full session UI depends on SP-02, while a minimal
vertical slice appears in SP-06 rather than leaving human gameplay to the end. Four-player proof is required
before advertising four-player support. Deck receiver work need not block a clearly Windows-only private beta;
it does block a release claiming Windows/Deck parity. A failed gate stays visible as pending with its evidence.

The owner provisions the disposable dev environment and applies its additive schema during SP-04 so SP-06 can
exercise real two-account routes early. SP-11 repeats the complete migration sequence and rollback rehearsal for
the final artifact set; database-backed verification is not deferred to the end of development.

## 8. Files and specialist ownership

Existing owning sources to inspect before each implementation task:

| Area | Current entry points | Planned responsibility |
| --- | --- | --- |
| Rooms/network | `src-tauri/src/zerotier.rs`, `src-tauri/remote/src/coop.rs`, `main/composables/coop-room.ts`, server `server/internal/zerotier/index.ts` | LAN repairs, scoped overlay lease/resource ownership |
| Personal Remote Play | `src-tauri/src/streaming.rs`, `src-tauri/remote/src/streaming_sessions.rs`, `main/composables/useStreaming.ts` | Maintain separate engine, pairing and session lifecycle |
| Launch/saves | `src-tauri/src/process.rs`, `src-tauri/process/src/process_manager/launch.rs`, `src-tauri/process/src/process_manager/save_sync.rs` | Launch intent, game identity, save/achievement/incognito policy |
| Optional addons | `main/components/StoreAddonsTab.vue`, `main/components/bigpicture/BpmStoreAddons.vue`, `main/composables/addon-shop.ts`, server `server/internal/addons/index.ts` | Combined built-in/service presentation without changing NCAA save protocol |
| Desktop/BPM | `main/pages/multiplayer.vue`, `main/pages/bigpicture/multiplayer.vue`, game-detail components, BPM library page and settings | New method-aware flows and accessible session controls |
| Server ownership/auth | `../drop-server/server/api/v1/client/streaming/`, `../drop-server/server/internal/clients/event-handler.ts`, `../drop-server/server/internal/acls/index.ts` | Preserve existing ownership; add scoped shared-play routes/capabilities |
| Persistence | `../drop-server/prisma/models/room.prisma`, `../drop-server/prisma/models/streaming.prisma`, `../drop-server/prisma/models/addon.prisma`, `../drop-server/prisma/migrations/` | New additive models/migrations; keep legacy records readable |
| Settings | `src-tauri/src/settings.rs`, `src-tauri/database/src/models.rs` | Defaults and allowed keys only for needed persistent preferences |
| Notifications | `main/composables/request-notifications.ts`, `../drop-server/server/internal/notifications/` | Typed shared-play invites/events; preserve request decisions and account-switch guards |
| Packaging/docs | `.github/workflows/release.yml`, `docs/map/build-release.md`, `../drop-server/docs/map/deploy.md` | Engine artifact verification, notices, supported combinations and rollback guide |

Proposed new code, not yet existing: client src-tauri/src/shared_play/ for orchestration; client
src-tauri/remote/src/shared_play.rs for authenticated DTOs; native/shared-play/ for helper/backend boundary;
main/composables/shared-play.ts and pure shared-play helpers; shared session components with desktop/BPM shells;
server server/internal/shared-play/ and server/api/v1/client/shared-play/; new Prisma models for the entities above.
Do not place executable addon code or schemas in the read-only drop-base submodules.

The Drop specialist owns accounts, API/schema, UI, helper supervision, launch policy and packaging. The recomp
specialist owns the Streets/ReXGlue adapter, runtime-specific player setup and actual-game diagnosis. They agree
on a versioned adapter contract and evidence format. Changing files outside these writable Drop workspaces is a
separate concrete task; this plan does not modify the prototype. Neither specialist marks a different runtime
supported based only on Streets. Preserve one original game/source copy and existing saves during testing.

## 9. Testing and measurement plan

### 9.1 Automated checks

- Rust unit/contract tests: valid/expired/replayed/wrong-device grants; state transitions and revision conflicts;
  input watchdog; seat leases; helper crash/restart; per-guest teardown; no unintended game kill; IPC bounds;
  owned-vs-foreign process cleanup; no-peer seeding and failed filesystem write retry.
- Frontend Node tests with explicit files: method availability, addon vs device readiness, invitation state,
  stale/error vs empty, identity-based roster focus decisions, account/server switching, late/duplicate events,
  rejoin/leave and host/guest action permissions. A fake engine exercises UI paths before hardware is available.
- Server: keep pure authorization/state/expiry helpers exported. Use existing toolchain assertion probes where
  runnable and record their exact coverage; do not install a new test runner. Typecheck alone is not behavioral
  verification. DB races/constraints and real request authorization need the disposable integration phase.
- Owner provisions a disposable dev database and runs migrations; test two-account HTTP flows against that
  verified dev deployment, including concurrent seat requests, transaction rollback, replay, cleanup retry and
  crash recovery. Never query the live NAS DB or run database-connected Prisma commands as an agent.
- Capture/receiver probes: synthetic frame pattern, known audio tone/channel map and independent controller IDs;
  malformed/oversized packets, queue pressure, decode failure and a slow guest. Never test only mocked routes.
- Run pinned Windows cargo check/test, frontend typecheck and affected explicit Node test files. Server generate,
  schema-only migration diff, Nuxt typecheck, scoped ESLint/Prettier and docs checks follow changed areas. Capture
  real exit codes and nonzero test counts. Linux code still needs Linux build/device runs.

Representative commands, using PowerShell exit handling:

```powershell
# src-tauri, for relevant native work
cargo +nightly-2026-04-20 check --all-targets 2>&1 | Select-Object -Last 60
"exit=$LASTEXITCODE"
cargo +nightly-2026-04-20 test -p drop-app zerotier:: --lib 2>&1 | Select-Object -Last 25
"exit=$LASTEXITCODE"
cargo +nightly-2026-04-20 test -p remote coop:: --lib 2>&1 | Select-Object -Last 25
"exit=$LASTEXITCODE"
# main, add each new shared-play test file explicitly when implemented
pnpm exec nuxt typecheck 2>&1 | Select-Object -Last 40
"exit=$LASTEXITCODE"
node --test tests/coop-room.test.ts tests/archipelago.test.ts tests/stream-targets.test.ts tests/addon-shop.test.ts tests/addon-play.test.ts tests/addon-cancel-turn.test.ts
"exit=$LASTEXITCODE"
```

New test names/crate filters must follow the chosen implementation. A filter matching zero tests is not a pass.
No broad formatter or clippy fix, no submodule edits and no unnecessary full-tree rewrites.

### 9.2 Required real-device scenarios

| Group | Required evidence |
| --- | --- |
| First gameplay | Streets host + one human guest, separate accounts/devices/networks; actual player selection and gameplay; leave/reconnect; normal save/load |
| General coverage | Exact installed Strikers/native port or ordinary local PC game without a source modification; different rendering/input runtime from Streets |
| Player count | Host + two receivers, then host + three guests; host physical controller remains stable; full lobby refuses extras cleanly |
| Admission | Invite/decline/cancel, code request plus host approval, wrong account/device, disabled user/feature, expired/replayed grant, host removes an actively controlling guest |
| Input | Simultaneous buttons, analog sticks/triggers, held control at disconnect, multiple local pads, guest device unplug, hot-plug-sensitive titles, reconnect to same seat and input suspension |
| Game lifetime | Guest quits/crashes, all guests leave, host stops sharing, host closes game, helper crash, host Drop crash/restart, server outage; no unwanted host game termination |
| Capture/audio | Windowed/borderless/fullscreen, alt-tab, minimize, target replacement, multiple monitors, resolution change, unrelated audio, silent title, device change and no desktop leakage |
| Network | Same LAN, two home networks, different ISP/CGNAT, overlay direct and relayed, unsupported direct path, loss/jitter/bandwidth cap and mid-match path failure |
| Privacy/accounts | Sign-out/account/server switch clears invitations/grants/engine access, old events ignored, local logs/bug reports contain no credentials or frames |
| Both UIs | Keyboard/mouse desktop; D-pad-only BPM; rapid changing roster, invite/leave/error flows, exit chord and focus/input-lock recovery after every overlay |
| Existing features | Personal Remote Play request/connect/stop, settings/manual pair, LAN both join orders, Goldberg preparation, Archipelago network coexistence, NCAA checkout/checkin and save exclusion |
| Installation/recovery | Clean install, missing/broken helper, unsupported driver, reboot required, interrupted update, old engine, failed repair, uninstall while active, rollback and offline start |
| Platforms | Windows host/receiver first; Windows host to Deck Game Mode/Linux receiver next; Linux/Deck host separately qualified |

Use exact game/build/OS/backend identities in the support matrix. Mark Untested, Experimental, Verified or Blocked
with reason/evidence; never equate a metadata Multiplayer tag with tested local-controller compatibility.

### 9.3 Performance and quality gates

Start with H.264 SDR, stereo and a 720p60 action-game profile, with 30 fps available for slower titles. Qualify
1080p60 next; HDR/high-refresh/advanced controller effects are later options. Verify hardware encode/decode and
show an explicit degraded software path if it is offered. Do not silently reduce an action game to 30 fps.

Measure capture, encode, queue age, network RTT/loss, decode/render, bitrate, dropped frames, host frame pacing,
CPU/GPU load, audio drift and input-to-visible-response. Report median/p95/worst intervals, guest count and actual
direct/relay path. Use a local baseline plus two-network runs and an input/frame marker or external high-speed
recording; do not subtract unsynchronized machine clocks and label the result end-to-end latency.

Proposed qualification targets, to confirm after SP-01: on declared hardware and a clean link of RTT <= 50 ms,
action-game input-to-visible-response p95 <= 120 ms, host frame-time regression <= 10% vs a same-scene baseline,
and <= 1% dropped stream frames over a 10-minute stable run. These are engineering goals, not promises across
arbitrary links. Use owner playability review as well, especially Strikers. Record board-game and action-game
results separately. If hardware/network misses the target, publish that combination as experimental or blocked.

No unbounded media queues, accumulating seconds of delay, stuck held input or one slow receiver freezing others.
Test a 30-minute session, a sustained host-plus-three-guest session and repeated reconnect/leave cycles before
private beta. Estimate upload from measured total guest traffic and headroom, not a single-client bitrate value.

## 10. Installation, schema compatibility and rollback

- Engine packages are platform/architecture/version specific, from approved sources, with authenticated artifact
  metadata and hashes, size/extraction limits and atomic staging. Preserve the last working version. Stop an
  owned helper before replacement; never overwrite a running executable or uninstall a shared system driver.
- Record backend and driver compatibility separately from the helper version. Keep the Shared Play engine,
  receiver, logs, and transient session state in their own managed paths.
- Keep runtime grants in memory. Persist only required settings and recovery identifiers in versioned atomic
  JSON with safe defaults where possible. If adding encrypted RON settings, apply serde defaults, initialize
  Default and add every editable key to ALLOWED_SETTINGS_KEYS. No pot install/mod-ledger format changes.
- Use additive handwritten PostgreSQL migrations after schema review. Keep legacy Room, StreamingSession and
  UserAddon service data readable. Contract/negotiate new capabilities so old servers show unavailable and old
  clients retain their existing features. Migration generation/type/schema comparison is offline only.
- Rehearse owner-applied migrations on a disposable dev snapshot, including existing pending achievement/update
  migrations. Coordinate names/order and backup recovery rather than assuming a clean database.
- Deploy server support disabled first, then compatible client/helper builds to a private test group, then enable
  the capability for those users. Owner performs migration, deployment, commits, tags and release.
- Roll back by disabling Shared Play and revoking its leases, restoring the last working client/helper artifact,
  and leaving additive data intact. Keep durable cleanup workers able to revoke old networks/grants. Do not
  perform a destructive down migration or erase saves to return to personal Remote Play/LAN operation.
- Publish component removal and error recovery instructions for desktop and Deck, including permission/reboot
  cases. A packaged component's presence is not proof it is runnable or its driver/input path works.

## 11. Completion gates and later work

**Prototype gate:** backend decision recorded, genuine two-account Streets session over the internet, admitted
guest controls a separate in-game player, and disconnect/revocation preserves host gameplay.

**Private beta gate:** general unmodified second runtime, host plus three guests, authorization/failure matrix,
both UIs, clean install/repair/rollback, measured performance and regression checks. Network/platform limits are
explicit. No claim of Deck support before SP-10.

**Public release gate:** owner-run migration/deployment rehearsal, verified component provenance/notices,
supported game/build/device matrix, private-beta issues resolved, user documentation and recoverable cleanup.
If only Windows has passed, release scope says Windows. Deck is included only after its receiver gate passes.

Later milestones: Linux/Deck hosting, additional verified game profiles, chosen backend's managed relay,
adaptive codecs/HDR, optional spectators or voice, and game-specific native-online/dedicated-server adapters.
They do not become implicit promises of the Shared Play addon.

Final documentation updates at implementation: multiplayer/streaming/addon/BPM/build maps, server auth/schema
and deploy maps, per-game support matrix, setup/troubleshooting, backend decision record, endpoint/engine
contract and acceptance results. Every task updates notes with files, exact checks, new string file:line and
what was not exercised. Say compiles, untested on device whenever that is the actual evidence.

## 12. Dev server and app setup

The development environment is the intended first implementation/test target. See the server's
`../drop-server/docs/runbooks/dev-environment.md`: local server at http://localhost:4000, local PostgreSQL
snapshot, separate dev data/certificates, and the debug Tauri client using drop-debug. The owner confirmed dev
database setup and migrations before startup. The dev sign-in page and signed-in native Store were observed.
The R: library mapping was unavailable and the dev ZeroTier controller was unconfigured. See the baseline for
details. Shared Play engine/session/addon integration is pending.

Dev uses a separate data root and skips automatic ZeroTier startup sweeps. Personal Remote Play's dev port and
native profile isolation are recorded separately in the baseline.
Run `scripts/shared-play-baseline.ps1` for a read-only Windows ports/binary fingerprint report. It never reads
secrets or confirms a database target/library write permissions on the owner's behalf.

1. Have the owner confirm the dev database target and apply required pending migrations to the local copy.
   Keep its certificates and integrations separate. No agent-run database-connected Prisma command, live DB
   access, fresh live dump or dev-server startup based only on an assumed database URL.
2. Restore/verify the documented read-only R: library mapping, using the dedicated drop-dev NAS account.
   Do not create empty folders to mask a missing share. Install/copy the chosen test games into a local writable
   sandbox with separate user-data/cache/save paths. A dev server's snapshot does not isolate a game's own saves.
3. Stage Shared Play helpers, receiver preferences and logs under an explicit dev root. Run the Streets bench
   on loopback and use a separate writable save/profile root for the first game probe. Track owned processes
   and reserve nonconflicting ports. System drivers remain machine-wide and need deliberate testing.
4. After configuration is verified, start the server with pnpm dev and the app with pnpm tauri dev. Pair the debug
   client to the dev server. Use two dedicated dev accounts; cloned user names do not imply safe test identities
   or isolation from external services. Keep production updater/release actions out of test builds.
5. For a second LAN device, use a reachable dev server address instead of localhost and configure the dev external
   URL/origin accordingly. For an internet friend, provide a restricted authenticated HTTPS dev endpoint or an
   appropriately secured private management route. Keep database ports and the Vite frontend private. Each device
   runs its own receiver/debug client; it does not access the host's localhost frontend to receive game video.
6. If testing ZeroTier provisioning, use a dev-specific controller/configuration and network namespace. Do not point
   dev cleanup at the production controller. Keep any management tunnel independent of the overlay being tested
   so a failed room join does not prevent reaching the coordination server.
7. Validate separately: local fake-engine/API/UI tests; two-device LAN media/input; then two accounts on different
   internet connections. A same-PC loopback test cannot qualify routing, real controller assignment or latency.
8. Record start/stop instructions, exact dev URLs/ports, game/engine roots, profile/receiver versions and cleanup
   ownership in the baseline record. Record no passwords, tokens or private keys. Confirm installed live Drop
   still works after each backend/driver/config experiment.

No live release is required to prove the new feature. Dev schema changes and feature code are still required
before the full Drop invitation/session path can be tested. Early standalone backend probes can run in their own
sandbox first. The owner runs dev migrations and any later deployment under the repository rules.

## 13. Immediate next step and planning validation

Qualify the Windows preview in the normal dev client with two paired accounts and a reachable private network.
Measure reconnect, latency and permissions before broadening availability. Leave UI cleanup until
its replacement has desktop and Big Picture acceptance evidence.
