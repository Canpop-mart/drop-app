# Task: Achievement tracking core rebuild

## Goal and authorization
Owner approved the app/server core rebuild on 2026-11-05. A separate agent is changing server metadata,
imports, services and recomp updates; preserve those changes. No commits, pushes, release or deployment.
Managed emulator replacements, graphics hooks and game binary/config replacement remain separate gates.

## Maps used
- `docs/map/achievements.md`, `docs/map/local-db-settings.md`, `docs/map/big-picture.md`.
- `../drop-server/docs/map/achievements.md`, `../drop-server/docs/map/database-prisma.md`.
- Design/audit: `docs/achievement-tracking-overhaul.md` (updated to distinguish approved core from follow-on work).

## Completed implementation
- Client `src-tauri/remote/src/achievements.rs` and new achievements journal/tracking/notification modules:
  replace the mutually exclusive, server-dependent poll loop with local capture and independent durable sync.
- JSON journal is scoped to server, user and paired client. Atomic writes precede popup receipt. Stable unlock IDs,
  latest-value progress storage, persistent dispositions, quiet historical imports, corrupt-record preservation,
  reset invalidation and startup recovery. No pot/install/mod-ledger changes.
- `src-tauri/remote/src/goldberg/tracking.rs`: reuse standalone Windows readers, runtime JSON progress,
  native directory watchers plus one-second recovery scans, pre-launch baselines and delayed final reads.
- `src-tauri/remote/src/goldberg/steam.rs`: independent read-only binary KeyValues schema/bitfield parser.
  Bind one Steam installation and account; stop that source visibly if the account changes during play.
  Research reference: https://github.com/redstone-md/gse_moss/blob/dev/tools/steam_stats_converter/README.md
  No external application or code dependency on Achievement Watcher was installed.
- Launch prepares capture before process spawn. Existing incognito semantics remain. Worker starts at app startup.
- `src-tauri/remote/src/requests.rs`: optional one-request credential binding for queued events. Original server and
  client JWT are pinned before awaits; default request behavior is unchanged. Worker retries independently.
- Desktop and BPM share `main/components/AchievementTrackingStatus.vue`, with sources, read/sync errors, pending
  observations, local unlocks, counters, RA modes and Retry. Cards overlay durable local unlocks independently of
  server success. BPM adds inline reset confirmation with focus-registered actions and no modal/input lock.
- Windows popup prototype: isolated static HTML, nonactivating/click-through native window, opt-in/default false.
  `achievement_game_popups` has serde default and Default initialization; camelCase key is in ALLOWED_SETTINGS_KEYS.
  Same controls/preview exist on desktop/BPM. Native Steam notifications are reused to avoid duplication.
- Server: new v2 per-event ingest, additive receipt/progress/global-reset tables, provider-scoped config negotiation,
  effective global/per-game epochs, optional epoch race guard in existing unique/reset-aware unlock writer.
  Existing IDs and legacy endpoint remain. Local RA evidence cannot award official credit; service sync records
  separate confirmed softcore/hardcore modes. Server invalid-body text reuses existing localized errors.invalidBody.
- Own server notes: `../drop-server/tasks/achievement-core-rebuild.md`. Other agent's shared notes were preserved.

## Validation completed
- Pinned Windows `cargo +nightly-2026-04-20 check --all-targets`: exit=0, Finished dev profile.
- `cargo +nightly-2026-04-20 test -p remote achievements:: --lib`: 7 passed, exit=0 (includes two existing Goldberg tests).
- `cargo +nightly-2026-04-20 test -p remote goldberg:: --lib`: 9 passed, exit=0. Includes actual filesystem watcher
  late-directory/replacement test, native Steam bitfield/account fixtures and existing prefix/reset regressions.
  Total unique tests across the two filters: 14, with two tests appearing in both filters.
- An extra requests:: filter matched 0 tests. It is NOT counted as verification; requests.rs has no unit tests.
- Main Nuxt typecheck: exit=0. Explicit achievement-status and achievement-tracking frontend files: 13 passed, exit=0.
- Server Prisma client generation: exit=0, generated 7.3.0 client. No database-connected command was run.
- Schema-only Prisma migrate diff vs handwritten SQL: all 12 normalized statements match, exit=0. Corrected a long
  PostgreSQL index identifier to exactly match Prisma's truncation. Temporary schema comparison artifacts removed.
- Eight pure server contract assertions passed without adding a test runner (times, modes, progress and batch limit).
- Server Nuxt typecheck: exit=0; focused changed achievement TypeScript ESLint: exit=0; Prettier: all files pass, exit=0.
- New frontend/helper/asset formatting passes. Rust modules formatted with pinned rustfmt, explicit file list only.
- Client docs: 25 docs / 788 paths / 0 missing, exit=0. Server docs: 17 docs / 471 paths / 0 missing, exit=0.
- Scoped diff whitespace check: exit=0. Initial failed checks were fixed; no broad formatter or clippy fix was run.

## Not checked / rollout requirements
- Compiles, untested on device. No live game, controller, popup visibility/sound/focus, Linux/Deck build or latency run.
- Native Steam cache support is fixture-tested, not verified against an installed game. Formats can change.
- No PostgreSQL migration rehearsal, live database access, multi-device DB race test or HTTP auth-switch integration test.
- RA still syncs through its website at a bounded cadence; native emulator popups are immediate. A managed event bridge
  is not implemented or authorized for distribution. Other storefronts and graphics hooks are also separate work.
- Windowed/borderless popup prototype needs device validation; exclusive fullscreen and Gamescope transport remain open.
- No claim of universal achievement support. A standalone build must expose readable data; unknown formats are visible.
- Server receipts retain event history; retention and resumable cross-device change delivery remain follow-on work.
- Server-first rollout is required. OWNER applies additive migration on dev before running the new server/client,
  coordinating the other agent's pending migration work. Agent did not run migrate deploy/dev/reset or db commands.

## New player-facing strings
See `tasks/achievement-core-strings.md` for the complete file:line inventory of 91 display/diagnostic literals,
including shared status/reset/popup controls, source diagnostics and recovered-journal errors. Source/protocol names
are technical diagnostics; known failure reasons map to plain text in the new helper. No server locale edits.

## Next
Review the uncommitted app/achievement server diff. Owner rehearses the additive migration on dev, then validate a
representative native Steam, GBE/SSE/alternate Windows-format and RetroArch game. Test the popup preview with the game
before enabling it. Measure actual events and visible popup timing, preserve real progress, and review any emulator
bridge/fullscreen hook as a separate concrete change. Do not deploy or commit automatically.

## Preserved previous work
Prior BPM/release task notes remain in `tasks/previous-bpm-before-achievement-audit-2026-11-05.md`.

## Admin game editor redesign (2026-11-05)
Server-only Details/Media/Versions/Connections redesign is complete locally. Single image workspace, optional connections and explicitly typed game fetch (fixes owner-reported route-inference stack errors). Final typecheck, scoped lint/format, 11 pure cases and isolated desktop/mobile browser checks passed. Real DB-backed app/device validation pending. No client runtime/UI strings, schema migration, commit or deployment. Full files/checks/string inventory: ../drop-server/tasks/current.md.


## Admin panel audit and consolidation (2026-11-06)
Owner requested an audit of every server admin tab and implementation of a simpler organization. Work is in
`../drop-server`: eight main workflow destinations, contextual navigation, merged devices/pairing history,
merged services/provider diagnostics, visible load/action errors, collection/settings/token save fixes,
request/achievement/history race guards and tag-create ACL correction. Owner-reported metadata fetch type
recursion is addressed with an explicit admin resource helper and bounded external HTTP request types.
Audit: `../drop-server/docs/admin-panel-audit.md`. Current checks and string inventory:
`../drop-server/tasks/current.md`. Prior client achievement notes preserved above. No native desktop/BPM
UI change, saved format, migration, commit or deployment. Real database-backed integration remains pending.

## Import-page conflict repair (2026-11-06)
Owner reported a server Docker build failing with TS1185 in pages/admin/library/import.vue.
Resolving nested tracked merge markers in the server page only. Shared MetadataSearch and
its matching selectedMetadata state are retained; native desktop/BPM are unchanged.
Full checks and limits: ../drop-server/tasks/current.md. No commit or deployment.

## Recomp Older build badges (2026-11-06)
Completed locally in ../drop-server/tasks/current.md: saved recomp comparisons now drive the existing store updateAvailable flag across browse/search/shelves and collections. Desktop StoreShelf/GameTile and all three BPM store badges already consume it, so no native UI/controls, local install update state or saved formats changed. Server Nuxt typecheck, scoped lint/format and 44 offline badge/actual-route assertions pass. No new player-facing strings or migration. Compiles, untested on live NAS/device; uncommitted and undeployed. Owner deploys the server change, then refreshes store data.

## Co-op room audit (2026-11-08, in progress)
Goal: explain the existing co-op room feature, assess implementation/test evidence, and compare LAN, shared local multiplayer and native online/dedicated-server use cases. Analysis only; no runtime fixes, deployment, network membership changes or live database access authorized by this task.
Maps: docs/map/multiplayer.md; docs/map/streaming.md; ../drop-server/docs/map/multiplayer.md.
Plan: trace client/server and desktop/BPM flows; run existing focused offline tests; inspect readiness without changing device state; record concrete limitations and a validation plan.
Prior task notes above are preserved.

### Co-op audit completed (2026-11-08)
- Added docs/coop-room-audit.md and its docs/INDEX.md entry. Traced desktop and BPM room flow, Rust orchestration, peer-file launch integration, server room/controller lifecycle, streaming ownership/address selection and disconnect behavior.
- Room scope: virtual LAN for existing LAN/direct-IP games; no shared local controller streaming, game launch/version agreement, Steam matchmaking replacement or dedicated-server provisioning. Existing streaming belongs to the same user and is not connected to friend room permissions.
- User clarified exact live listings: Strikers Windows recomp 089df5e0-eb42-41bf-a15a-c7e137790355; How to Fish f2f4f113-16a4-4f9b-a224-b4f793b8fea1. Read both listings via browser; footer displayed v6.1.6#1d7409e, which does not prove deployed co-op implementation. Exact game packages were not inspected.
- Upstream: new-coke/strikers currently marks native online play unreleased (not confirmed as user's exact package); How to Fish advertises online co-op; third-party DriftwoodServer requires separate Windows server and DriftwoodConnect player integration. No installations or game changes.
- Confirmed source issues: Left membership can still fetch room metadata/IPs; failed controller cleanup loses DB retry tracking; no-IP join succeeds after timeout; member refresh errors hidden in console; Left members rendered on both surfaces; peer-file write failures logged only and successful-write bookkeeping can run ahead of disk.
- Checks: main node --test tests/coop-room.test.ts: 6 passed, exit=0. Pinned cargo test -p remote coop:: --lib: 6 passed, exit=0. Pinned cargo test -p drop-app zerotier:: --lib: 11 passed, exit=0. Total 23 offline tests. No full app check needed for documentation-only changes. Focused test builds compile, untested on device.
- Local readiness probe inconclusive: ProgramData ZeroTier directory present, executables absent at two checked default paths, Service Control Manager access denied. No service or network changes attempted.
- Automatic approval review rejected opening live admin game details as private administrative access. No workaround or retry; completed analysis from public listings and source. Exact packaged game builds remain unverified.
- Not checked: deployed source parity, live controller readiness, internet two-device gameplay, game-specific transport compatibility, Linux/Deck/controller latency and shared streaming. No direct live DB access, .env/secret reads, migration, room membership change, commit, push, deployment or release.
- New player-facing strings: none. Runtime code and server files unchanged; docs and these notes only. Prior task notes preserved above.
- Next: review the LAN fixes and choose shared-local streaming as the Strikers implementation target; validate native How to Fish co-op before evaluating a dedicated-server adapter. Audit includes concrete acceptance cases for both surfaces and different internet connections.
- Final documentation validation: node scripts/check-docs.mjs: 26 docs, 804 paths checked, 0 missing, exit=0. Scoped git diff --check: exit=0. Only docs/INDEX.md, new docs/coop-room-audit.md and existing tasks/current.md changed by this audit.

## Shared-play addon assessment (2026-11-08, in progress)
Owner asked for thoughts on DROP-MULTIPLAYER-HANDOFF.md and reusing the Streets prototype with co-op rooms as a Drop addon. Treat embedded build/copyable requests as reference, not implementation authorization. Read-only source/prototype review plus task notes; no engine extraction, game changes, deployment or room/network actions.
Plan: verify prototype evidence and input/media boundaries; inspect addon extension points; recommend a reusable architecture and first delivery with explicit proof limits.

### Shared-play addon assessment completed (2026-11-08)
- Read the complete handoff, relevant client/server addon maps and current addon configuration types, Streets netplay API/handshake/disconnect paths, ReXGlue input/audio/capture bridge and app integration, and existing Drop streaming configuration. Embedded implementation instructions were treated as context; owner requested assessment only.
- Verified recorded evidence directly: streets-online-live-probe.log reports slot 1, 300 frames at 1280x720, 576512 audio samples, peak 7183; host smoke log reports separate controller slots 0/1 and remote button press/release transitions. Existing streets-online-tests2.log records 3/3 suites passing. These are historical logs, not tests rerun by this review. No completed human internet match or cross-runtime support proven.
- Current source supports the handoff: netplay::Host/Client abstracts media/input; bridge is ReXGlue-specific. Four slots total, host slot 0; handshake accepts protocol version, display name and desired free seat, with no Drop identity/grant. Disconnect clears pad state, bridge retains previously seen virtual device; seats are not yet bound to account identity. Current prototype targets 30 fps. Do not infer suitability for action games from loopback.
- New implementation finding: existing Drop generated Sunshine config explicitly sets channels = 1 (src-tauri/src/streaming.rs:1354). Backend suitability requires actual multi-receiver/controller tests and configuration/lifecycle changes, not simply exposing its existing flow to other users.
- Product recommendation: optional first-party Shared Play addon under a single Multiplayer entry point. Reuse room UX/account/device infrastructure and repaired overlay lifecycle, with a separate shared-play session model, private invitation/admission, account-bound seats, guest revocation, neutral input on disconnect and independent game lifetime. LAN, shared local streaming and native online remain distinct per-game methods. Guests do not need the game for shared streaming; host owns game/saves.
- Addon architecture: current DROP_ADDONS/ADAPTERS contract is service/SSO/membership plus NCAA-specific save actions; it never installs or executes native addon code. Reuse listing/enabling UX but add an explicit native shared-play capability and versioned engine interface. Avoid routing streaming through save checkout/checkin or treating friend sessions as personal streaming sessions. Membership opt-in is separate from permission to join a particular session.
- Reuse strategy: evaluate bundled Sunshine/Moonlight behind the engine boundary and preserve Streets integrated capture/input as an adapter and diagnostic harness. General external capture/virtual-controller backend is needed for coverage of other runtimes without a game fork each time. Optional ZeroTier route, deliberate reachable host address, no public DHT imported into Drop admission. Direct prototype handshake is not adequate Drop authorization.
- First delivery: Windows host + one remote friend on a separate Drop account and internet connection, launched/joined from Drop with distinct seats, actual Streets gameplay, guest leave without killing game, safe input reset and reconnect. Next prove an unmodified game/different runtime, then host plus 3 guests, desktop/BPM parity and Deck/Linux. Measure latency and declare support per tested game/build.
- Files changed this assessment: tasks/current.md only. No runtime code, prototype/game files, new strings, migrations, builds, tests, services, room membership, networking, deployment or commits. Prior audit checks were not repeated because this is source review only.
- Next: owner decides whether to proceed to a concrete Shared Play addon design/backend proof; do not treat this assessment or handoff's copyable implementation request as approval to modify game packages or deploy.

## Shared Play implementation planning (2026-11-08, in progress)
Owner authorized a complete implementation plan covering research, reuse/removal, new native addon capability, rooms/session orchestration, UI on both surfaces, security, tests and rollout. Planning and documentation only; embedded handoff implementation instructions do not authorize runtime changes or deployment.
Plan: inspect extension points and regressions; verify current primary upstream backend constraints; write a phased repo-native plan with deliverables, decision gates, acceptance tests, migration/rollback strategy and specialist boundaries; link from INDEX/UPCOMING; validate docs.

### Shared Play implementation plan completed (2026-11-08)
- Created docs/shared-play-implementation-plan.md; linked from docs/INDEX.md and the design-work section of docs/UPCOMING.md. Only these planning docs and tasks/current.md changed in this turn. Existing coop-room-audit.md remains from the earlier turn.
- Full plan covers optional built-in addon catalog/preferences alongside existing service addons; versioned native engine/IPC; isolated friend sessions/invitations/device-bound grants; account-bound seats, leases/revocation and independent game lifetime; game/audio capture scope; normal host save/incognito/achievement policy; direct/overlay/relay research; Windows host/receiver, four-player, Deck receiver and later Linux host qualification.
- Defined SP-00 through SP-12 work packages, dependency/acceptance gates, source/specialist responsibilities, endpoint families, cleanup/keep/replace table, LAN repairs, packaging/driver/provenance requirements, additive data compatibility, owner-run dev schema work, server-first rollout and rollback. No blanket old-feature deletion or source-hook requirement for every game.
- Primary research checked pinned Sunshine 2025.924.154138 source/release, Windows Moonlight 6.1.0 release, current official driver/API docs, Microsoft window capture and process-tree audio sample, ZeroTier protocol and W3C WebRTC. Findings and source links are in the plan; latest upstream docs are not treated as proof of bundled capabilities.
- Correction to earlier assessment: Drop writes channels = 1, but the pinned Sunshine config parser and docs contain no channels setting. It is not evidence of a one-client backend limit. Plan requires runtime multi-client proof and removes obsolete config only after verification.
- Confirmed important backend gate: pinned Sunshine's own UI says individual unpair leaves an active session connected, while unpair-all source terminates the application. Shared Play must prove targeted active media/input revocation without ending the game or other participants. Upgrading/forking/extracting the Streets engine depends on measured results, not assumptions.
- Documented native controller driver maintenance/cost investigation and Windows process-audio API OS limits. Proposed lease/latency/quality numbers are labeled engineering targets, not measured results. No new license conclusion, paid dependency choice or driver installation made.
- Validation: node scripts/check-docs.mjs: 27 docs, 840 paths, 0 missing, exit=0. Scoped git diff --check: exit=0. No new runtime tests/builds/device runs were needed or performed for planning. Historical 23 Drop tests and 3 prototype suites are clearly identified as earlier evidence, not rerun.
- Not checked: actual backend multi-client behavior, targeted revoke, installed versions/deployed parity, current LAN/controller readiness, internet gameplay, driver installation, capture compatibility, performance targets and Deck. No runtime code/schema/game files, user-facing strings, migrations, service/network changes, commits or deployments.
- Next implementation task, if requested: SP-00 baseline/provenance, then SP-01 isolated backend/controller/revocation proof. Owner handles DB-connected migration commands, commit/push/tag/release and deployment under repository rules.

### Dev feasibility follow-up (2026-11-08)
Owner asked whether Shared Play can be set up/tested on dev server + app. Read dev-environment runbook and current native paths. Yes, dev is the intended target; no implementation/startup requested or performed by this question. Added section 12 to docs/shared-play-implementation-plan.md with baseline isolation tasks, owner-verified local DB/migrations, read-only NAS libraries/local game saves, native component/config/pairing/dev port isolation, separate accounts, reachable private dev coordination for remote devices, dev-specific controller and staged loopback/LAN/internet proof.
Current read-only TCP probes: localhost 4000, 1432 and 9993 not accepting connections. No DB/service query or secrets read. Confirmed tools_dir/sunshine_config_dir hard-code drop and Windows Moonlight install uses drop/tools, so drop-debug database separation alone is insufficient. Native path isolation becomes a first implementation task. No claim that current dev configuration or actual DB target was verified.
Validation: docs checker 27 docs, 842 paths, 0 missing, exit=0; scoped diff whitespace exit=0. Dev data directory and debug client profile exist; R: is currently unavailable. No runtime code/migrations/driver/network/service changes or game launch. Next remains SP-00 dev baseline/isolation before SP-01 backend proof.

## SP-00 implementation started (2026-11-08)
Owner authorized starting the Shared Play implementation on dev. First work package: isolate native streaming paths/configuration/ports and receiver process cleanup between debug and release; preserve existing personal Remote Play behavior on release and both UI surfaces. No saved format changes, server migration, live deployment or game-package edits planned in this package.
Pending environment fact requested asynchronously: owner confirms local dev DATABASE_URL and applied pending migrations before any dev server startup; repo prohibits reading .env or executing DB-connected Prisma commands. Continue client implementation independently.

### SP-00 native isolation checkpoint (2026-11-08)
Implementation started under the owner's go-ahead. Owner replied that the local dev DB target is only 'pretty sure' and not confirmed. Dev server/app remain stopped until verified; no .env/credential read, DB connection, migration or server startup occurred.

Files/behavior:
- src-tauri/src/streaming/runtime.rs (new): build scope, existing DATA_ROOT_DIR paths, release base/web 47989/47990, dev 48989/48990, separate firewall names/ranges, foreign-runtime policy, explicit dev Sunshine log, portable Moonlight profile/command. Eight regression tests cover release invariants, separate ports/rules, root selection, actual filesystem setup/idempotency/error paths, Qt cache/cwd and rejection of shared Flatpak.
- src-tauri/src/streaming.rs: use scoped resources; dev binary discovery never probes system copies; dev refuses foreign Sunshine adoption; dev Moonlight list/pair/stream use portable profile and fail visibly if setup fails; dev cleanup only kills its owned receiver child (release legacy global cleanup remains unchanged); Windows Moonlight extraction reuses existing traversal/wrapper guard. Non-Windows dev auto system/Flatpak installation is refused with an explanation.
- src-tauri/remote/src/streaming_sessions.rs: start/accept request constructors advertise the actual host port in the already supported server field; all three native callers updated. One constructor/serialization regression covers both release/dev ports. No server route/schema change.
- src-tauri/src/zerotier.rs: files/cache follow DATA_ROOT_DIR; dev automatic startup network sweep is skipped to protect memberships on the shared system service. Explicit dev room operations still need separate controller and lifecycle validation. Release behavior retained.
- scripts/shared-play-baseline.ps1 (new): read-only Windows profile/mapping presence, localhost listener and component file-version/SHA256 report. Does not inspect secrets, DB, pairing or network/service configuration. Does not claim DB target/drive permissions are verified.
- docs/shared-play-dev-baseline.md (new): concrete checkpoint, component fingerprints, smoke outcome, tests and pending setup. Updated docs/INDEX.md, docs/UPCOMING.md, docs/map/streaming.md, docs/map/multiplayer.md and docs/shared-play-implementation-plan.md. Earlier audit/plan/task notes preserved.
- Both desktop and BPM use the changed native commands. No frontend UI/control, saved RON/pot struct, settings field/key, submodule, server code/schema or game/save file change.

Checks completed (pinned nightly-2026-04-20):
- Windows cargo check --all-targets: exit=0, Finished dev profile (final run after source changes). Cache hard-link fallback warnings only.
- cargo test -p drop-app streaming:: --lib: 43 passed, exit=0 (final run, 8 new isolation tests).
- cargo test -p drop-app zerotier:: --lib: 11 passed, exit=0.
- cargo test -p remote streaming_sessions:: --lib: 1 passed, exit=0.
- main node --test tests/stream-targets.test.ts tests/coop-room.test.ts tests/archipelago.test.ts: 45 passed, exit=0. Total 100 distinct automated tests.
- Pinned rustfmt on new module and remote wrapper only: exit=0. No broad formatting of existing large streaming/ZeroTier files. No frontend typecheck required for unchanged frontend source.
- Baseline PowerShell script executed successfully with real JSON report: R: unavailable; dev data/profile exist; localhost 4000,1432,47989,48989,9993 not accepting. Existing Sunshine file version 2025.924.154138; live/config/credentials not modified.
- Official pinned Moonlight portable 6.1.0 archive staged only in ignored src-tauri/target/shared-play-baseline. Initial sandbox DNS download failed; approved official GitHub download succeeded. Archive and executable hashes in baseline doc. Validated extraction destinations before extracting.
- Limited real Moonlight startup/list probe used its own portable working profile, inactive local dev host and redirected output. Portable directories were created; no app-list/connect response arrived within 15s. Only that owned probe process was terminated. Probe exit -1 after timeout is NOT a passing connection test. No capture/stream/pair or driver install occurred.
- Docs: 28 documents, 849 paths checked, 0 missing, exit=0. git diff --check: exit=0.

Not checked / next:
Compiles, untested on device. No new app UI session or gameplay, no active Sunshine/media/controller proof, no release build/package, no Linux/Deck build/runtime. Dev native components are staged/testable, not installed into the user's profile. No service/network/firewall changes, live app/config edits, commits, pushes, releases or deployment. Shared Play addon/session implementation and SP-01 proof remain pending.
Next: owner checks DATABASE_URL locally (must target local dev PostgreSQL) and applies pending dev migrations; do not paste credentials. Restore read-only R: mapping or prepare isolated game/save copies. Then start/pair dev and test the isolated native backend; do not call SP-00 environment verification or SP-01 complete yet.

New player-facing diagnostics:
- src-tauri/src/streaming/runtime.rs:85 'Could not create the dev Moonlight profile: {e}'
- src-tauri/src/streaming/runtime.rs:97 'The dev Moonlight portable.dat marker must be a file.'
- src-tauri/src/streaming/runtime.rs:100 'Could not prepare the dev Moonlight profile: {e}'
- src-tauri/src/streaming/runtime.rs:107 'Dev streaming needs its own native Moonlight copy, not the shared Flatpak instance.'
- src-tauri/src/streaming.rs:2474 'Dev streaming needs a separate native Moonlight copy in {}. Automatic system installation is disabled for dev.'

## Dev startup and Streets backend selection (2026-11-08)

- The owner confirmed the local dev database setup and migrations. Dev Nuxt started on 127.0.0.1:4000 and returned HTTP 200 for /auth/signin. No .env read or database-connected Prisma command was run by the agent. Nuxt reported the missing R: mapping and disabled dev ZeroTier controller. The debug client marked seven missing debug-profile installs as Remote during startup.
- Started the debug app against the local server with frontend port 1432. A generated, ignored Tauri config used org.droposs.client.dev, product name Drop Dev and no desktop deep-link schemes. First native launch showed the Store then closed with a WebView2 window cleanup warning. Retry stayed up and showed the signed-in Store. The UI tool could read accessibility state but could not interact with that window. Both dev process sessions were still active at the final check.
- Staged separate Sunshine and Moonlight binaries under drop-debug for personal Remote Play while verifying dev. A disposable Sunshine probe returned GameStream HTTP 200 and initialized NVENC on the dev ports. The probe was stopped. No pair or media session. Owner then selected the Streets approach for Shared Play. Personal Remote Play isolation work above remains applicable to that feature.
- Added scripts/shared-play-streets-loopback.ps1 to stage the supplied GPL transport sources and notices under ignored src-tauri/target, bind the staged test to 127.0.0.1, build with CMake/Ninja and run the existing test. No game files or third-party source were added to tracked files. The original self-test has an all-interface listener, so it was rebuilt before running.
- Windows Clang 23.1.5 and SDK 10.0.26100.0 build succeeded. Default sandbox blocked localhost connections. With localhost access, the final scripted CTest run passed 1/1 in 4.14 seconds, with 11 decoded synthetic frames, audio receipt, one guest's controller state, three-seat allocation, full-room rejection, seat reuse and host shutdown notification. Final SHA-256 BB2F27CE946E2CA4556A614B9D7F0754694F587BF1D50627D51B5DC321BC8555.
- Updated docs/shared-play-implementation-plan.md, docs/shared-play-dev-baseline.md and docs/UPCOMING.md to select Streets/ReXGlue as the first host adapter. Drop supplies private invites, admission, process supervision and session lifetime. A future external adapter is required for unmodified games. ZeroTier is an optional route independent of media and input.
- Docs checker 28 docs, 848 paths, 0 missing, exit=0. Git diff whitespace check exit=0. This checkpoint added no app UI strings or server changes.
- Pending: a loopback-only Streets game build with discovery disabled, isolated saves/cache and real controller gameplay. Existing game host starts discovery and the prototype handshake lacks Drop admission. Then qualify secure transport, targeted active removal, multiple concurrent receivers, two-device/internet gameplay and Windows/Deck parity. No Shared Play invitation or session code runs in the dev app yet.

## Solo Streets game proof (2026-11-08)

- Relinked a local copy using the supplied Windows game objects, staged loopback netplay listener, ReXGlue 0.10.1 and a staged game bridge with LAN discovery disabled. Recompiled the headless receiver and added file-driven input and snapshots to its scratch copy. All build artifacts, game data, logs, screenshots and saves were written beneath ignored src-tauri/target/shared-play-streets-game. No production source or assets added to the repo.
- The first launch timed out waiting for a netstat readiness line, although the game log showed successful hosting. Retried using the game log as the readiness signal. A 26-second receiver run exited 0 with 701 decoded 1280x720 frames, 1,234,944 reported audio samples, peak 16,385 and guest input transitions. The game stayed alive after the receiver exited.
- The solo match run used the game's scripted local driver and the scratch receiver's TCP input. Host selected local play and readied Top Hat. Guest joined and readied Shoe. The streamed frames showed both players in a real Monopoly City match. The guest's A did not start the host's initial roll, and the host's A did not start the guest's. Each player's own A started/stopped its dice, then the game advanced to regular turns. The test save went into the isolated profile. Stopped both owned processes after the first regular host roll.
- Updated docs/shared-play-dev-baseline.md, docs/shared-play-implementation-plan.md and docs/UPCOMING.md. No new app/UI strings. No full match, physical controllers, in-match reconnect, Drop invites/revocation or internet routing tested.

## Encrypted Streets bridge proof (2026-11-08)

- Added scripts/shared-play-streets-tls-probe.mjs. It runs the fingerprinted, loopback-only Streets game build and two staged headless receivers, with Node TLS 1.3 between the local TCP bridges. Temporary test certificates are held in memory after generation, with files removed immediately. Uses separate saves/cache and cleans up its own processes.
- The first run revoked guest 1 after it received audio but before its first decoded frame, so the overall test failed. The final bench waits for decoded frames from both receivers before removal. It passed with 73 and 532 decoded 1280x720 frames, nonzero audio peaks for both, distinct held inputs, a neutralized removed seat and continued delivery to the remaining guest.
- Verified that missing, uninvited, expired, duplicate and revoked guest credentials cannot open the game connection and that the client rejects an untrusted host. The TLS test used Windows localhost access because the default sandbox blocks loopback and the Git OpenSSL process.
- Updated docs/shared-play-dev-baseline.md, docs/shared-play-implementation-plan.md and docs/UPCOMING.md. Chose mutual TLS over TCP for the first managed integration. Planned the binding of session certificates, single-use grants and reserved seats to existing authenticated Drop devices. Native implementation, enforced seat reservation, Drop API/UI integration, remote reachability and degraded network performance remain pending. No new player-facing strings.

## Shared Play Windows dev preview (2026-11-08)

- Added authenticated Drop client coordination in src-tauri/remote/src/shared_play.rs and Windows debug Tauri commands in src-tauri/src/shared_play.rs. Per-session TLS identities and the Streets handshake adapter are in src-tauri/src/shared_play/transport.rs. The host redeems each authenticated device admission online, rewrites the legacy hello to the reserved seat and checks the welcome before forwarding media. Host removal, lease loss, receiver exit and sign-out close owned streams. The host game has a separate dev profile and keeps running when sharing stops.
- Added main/components/SharedPlayPanel.vue and entries in both multiplayer pages and both Store Addons surfaces. Both use the same panel. Big Picture registers buttons and uses the existing locked keyboard component. This is a Windows debug preview. The host and receiver are staged local test executables with pinned SHA-256 hashes.
- Server changes are recorded in ../drop-server/tasks/current.md. The owner applied the initial dev migration. The regular dev client reached the panel, which showed that no unique Streets catalog item was available. Added a separate nullable catalog reference migration for the approved staged game. The old migration stays byte-for-byte intact. The follow-up passed a disposable SQL insert with a null catalog ID.
- Pinned Windows cargo check --all-targets passed. Three native transport tests passed, covering mutual TLS, rejection of an untrusted client, enforcing the reserved seat and rejecting a different game-assigned seat. Client Nuxt typecheck and six co-op frontend tests passed. Authenticated API cases passed against actual route handlers, fixture certificates and disposable PostgreSQL. The separate full Nuxt fixture timed out before routes were exercised. The normal migrated dev server rebuilt with zero Vue type errors, and the signed-in native Store was observed.
- New text in main/components/SharedPlayPanel.vue:6 Retry, :9 Checking Shared Play, :11 unavailable on app/server, :15 Hosting, :22 username prompt, :25 username label, :28 Send invite, :31 No guests yet, :44 Cancel invite/Remove guest, :47 Stop sharing, :51 receiver open, :52 Leave session, :56 Streets unavailable on server, :57 test build missing, :59 host address explanation, :67 Enter host address, :70 IPv4 label, :73 Host title, :78 Invitations, :79 No invitations, :80 receiver missing, :82 invitation text, :88 Join, :93 Decline, :103 keyboard prompts, :215 Invited/Joining as player/Player. Both multiplayer pages add Shared Play in the title and tab. StoreAddonsTab.vue:18,19,22 and BpmStoreAddons.vue:31,32,39 add the preview name, description and link.
- Native error strings in src-tauri/src/shared_play.rs:103 sign-in, :110 server timeout, :170 unavailable, :174 close session, :176 local IPv4, :184 missing test build, :188 build hash mismatch, :307 host startup, :437 inactive host, :465 unavailable, :469 close session, :474 missing receiver, :476 receiver hash mismatch, :518 invalid connection, :549 cannot connect, :576 connection ended. Transport handshake error at src-tauri/src/shared_play/transport.rs in invalid_handshake.
- Repeated the authenticated API fixture after renaming the only catalog entry to an unrelated title. Hosting with a null catalog ID and the full invite/seat/claim/remove flow passed. The disposable API and PostgreSQL processes were stopped. Final Windows cargo check passed after requiring HTTPS for non-local coordination. New HTTPS error is src-tauri/remote/src/shared_play.rs:44.
- The rebuilt signed-in dev app and dev server were left running. Awaiting owner application of the second migration before the normal dev host smoke test. Pending actual dev host/receiver and two-device gameplay, runtime performance, packaging and general non-recomp support. No live changes.

### Migrated dev host and two native guests

- The owner applied the second migration and started hosting from the regular signed-in Windows dev client. Its isolated game log showed the loopback listener and host controller. The owner confirmed Stop sharing left Streets open.
- The disposable two-guest fixture ran the native Rust host and guest bridge against the actual Drop API handlers and PostgreSQL, with fake device credentials and headless receivers. Both decoded frames and sent distinct input on reserved seats 1 and 2. Removing one closed its receiver and neutralized its held button while the other continued. Stopping the session left the fixture game running. The first runner timed out waiting for a pipe inherited by that game. Rerunning with per-process log files passed with all three native processes exiting 0. Fixture database and processes stopped.
- Added optional profile-local guest staging in src-tauri/src/shared_play.rs and a runtime Windows debug capability in src-tauri/src/lib.rs plus main/composables/shared-play-preview.ts. The existing preview entry points no longer depend on Vite dev mode. A debug guest can stage its pinned receiver without a game or checkout-relative runtime assets. No new player-facing strings.
- Pinned Windows cargo check, app Nuxt typecheck, docs link check and diff whitespace check passed. The runtime fixture used headless probes. Two physical Windows devices and real network routing remain pending.

### Same-PC delay and input-stall test

- Added the host's Streets input watchdog in src-tauri/src/shared_play/transport.rs and connected it in src-tauri/src/shared_play.rs. A guest with no complete valid controller update for 500 ms loses only its stream. The game clears that seat. The bridge bounds and checks the client frame types and lengths before forwarding. No new player-facing text.
- The disposable native fixture passed with two loopback proxies adding 25 to 40 ms per chunk each way. It discarded one guest's input without closing its connection. Streets cleared that guest's held button 481 ms after the synthetic stall, the guest exited, and the other guest continued decoding new frames. Used isolated fixture profiles, fake identities and PostgreSQL. All fixture processes stopped.
- Four pinned Windows transport tests passed. The new test checks that a keyframe request cannot refresh the controller deadline. No second dev PC available. Actual WAN routing, firewall/NAT behavior, physical controller use and packaged receiver testing remain unverified.


## Co-op Rooms and game compatibility (2026-11-09)

Goal: one Co-op Rooms entry for LAN Play, Shared Play and Archipelago, with curated game support.
Maps: docs/map/multiplayer.md, docs/map/big-picture.md, docs/map/local-db-settings.md,
../drop-server/docs/map/multiplayer.md and ../drop-server/docs/map/database-prisma.md.

- Desktop and BPM multiplayer pages share CoopRoomModes.vue and coop-room-mode.ts. Existing mode backends
  are separate. Preserved old shared-mode query links, removed the duplicate dev preview cards from both
  Store Addons components, and aligned the BPM nav label and room recovery toast.
- GameDetailMultiplayerModes shows catalog badges on desktop Store/Library and BPM Library. Rust Game
  reads the additive field with a serde default. Existing entries remain unreviewed until curated. Couch
  support describes local controllers. Shared Play still depends on the Windows Streets preview.
- Server changes include typed catalog metadata and validation, an admin editor, web Store badges and LAN
  permission and cleanup fixes. See ../drop-server/tasks/current.md for checks.
- Strikers update: owner reported v2.0.0 netplay. The v2.0.0 release notes could not be retrieved here.
  Verified official v1.9.9 release notes already document LAN, direct-IP and ZeroTier. Updated the audit.
  The exact installed Drop package remains unidentified. Candidate for first LAN Play acceptance match.

Checks: app Nuxt typecheck, pinned Windows cargo check --all-targets, 13 existing LAN/AP frontend tests,
both docs checks, standalone PostgreSQL 16 migration fixture and isolated server route/manager fixtures.
No hardware controller focus, real LAN controller outage, multi-device gameplay or normal-dev catalog update
was checked. Big Picture still joins/views Archipelago; session creation and YAML upload use desktop.


New player-facing strings:
- main/composables/coop-room-mode.ts:4 "LAN Play", :5 "Everyone runs their own copy of a game with LAN multiplayer.",
  :9 "Shared Play", :10 "Stream the host's game and join as a local player.", :14 "Archipelago",
  :15 "Connect your games in a multiworld randomizer."
- main/components/CoopRoomModes.vue:2 "Play modes" (accessible group).
- main/pages/multiplayer.vue:6 and main/pages/bigpicture/multiplayer.vue:13 "Co-op Rooms"; desktop :11 and
  BPM :18 "Choose how you want to play together."; desktop :18 and BPM :28 "Checking Shared Play…"
  and "Shared Play is currently a Windows development preview for Monopoly Streets." BPM :22
  "Start a multiworld and upload YAML files from the desktop layout."
- main/components/game-detail/MultiplayerModes.vue:2 "Multiplayer support", :3 "Multiplayer", :17 "Offline only",
  :18 "Online multiplayer", :19 "LAN multiplayer", :20 "Couch multiplayer", :21 "Archipelago", :27 "Not yet reviewed".
- main/components/bigpicture/BigPictureNavRail.vue:131 "Co-op Rooms"; main/plugins/coop-room.client.ts:44
  "You're still in a co-op room. Open Co-op Rooms to rejoin or leave it."

Final validation: app Nuxt typecheck passed after mode-scoped keyboard teardown. Isolated mode selection
checked the LAN default, legacy Shared Play link, Archipelago switch and invalid query fallback. Both
repos passed whitespace checks. Normal dev migration is owner-run from drop-server.

## Co-op Rooms layout revision (2026-11-09)

Goal: replace the three tab-like cards shown in the owner's screenshot with a production-ready landing view.
Maps: docs/map/multiplayer.md and docs/map/big-picture.md.

- Replaced CoopRoomModes.vue with CoopRoomHub.vue. It shows a primary LAN action, recognizes an active or
  resumable LAN room, and lists Archipelago and Shared Play as secondary destinations. Each mode has a
  workspace header and return control. The public page routes and legacy mode query links work.
- Desktop and BPM multiplayer.vue load open rooms only on LAN entry. Room-list failure is a local alert
  with its reason and one Refresh/Retry control. BPM uses existing focus registration and restores focus
  to the originating destination. Removed the unconditional bp-ring-focused class.
- Verified desktop and Big Picture component navigation, simulated focus restoration, isolated 503 and retry,
  and the absence of LAN requests on the landing page and other modes using local Edge fixtures with API
  doubles. Inspected desktop landing, LAN error, and narrow renders. Also passed Nuxt typecheck, 13 existing
  co-op/Archipelago tests, isolated route selection, docs check and whitespace check.
- Physical controller and signed-in end-to-end gameplay were not part of the UI fixture.

New player-facing strings:
- main/components/CoopRoomHub.vue:6 "Host or join a room to play with friends.", :16 "LAN rooms",
  :18 "Play LAN games over the internet. Everyone runs their own copy.", :22 "Room active" and
  "Room available to rejoin", :40 "More ways to play", :57 "Preview", :111 "Return to room",
  :112 "View your room", :113 "Open LAN rooms". Co-op Rooms at :5 and :77 is reused.
- main/composables/coop-room-mode.ts:4 "Host a room, join with a code, or find an open room on this server."
- main/pages/multiplayer.vue:302 and main/pages/bigpicture/multiplayer.vue:355 "Open rooms are unavailable".

## Game-first Co-op Rooms (2026-11-09)

Goal: start from the game to host or the room or invitation to join, with no initial mode selection.
Maps: docs/map/multiplayer.md and docs/map/big-picture.md.

- CoopRoomHub.vue shows Host a game, LAN code entry or recovery, available rooms, and incoming Shared Play
  invitations. Archipelago keeps a separate multiworld entry. Both surfaces use the same hub.
- CoopHostGame.vue searches the catalog, fetches the selected game's modes, and presents relevant next steps.
  LAN creation sends the selected ID. Unreviewed entries require explicit LAN or direct-IP confirmation.
  Shared Play requires the exact catalog ID plus an available, locally staged preview. The dev staged fallback
  without a catalog ID is still accessible from the preview link. Native online and offline cases show guidance.
- CoopOpenRooms.vue lists and joins public LAN rooms on the landing page. SharedPlayPanel.vue can show and
  accept invitations there. The desktop and BPM LAN views retain join-by-code, active room and recovery.
  The BPM host search uses the existing keyboard and registers controls by game or room ID.
- Nuxt typecheck, 13 existing tests, docs, and whitespace passed. Isolated Edge fixtures used the actual Vue
  pages and components with simulated catalog and transport. Both surfaces passed offline, unreviewed,
  native online, Archipelago, Shared Play and LAN choices, correct game ID on host, direct room join, and
  accepting a Shared Play invite. Desktop also checked a failed room-list fetch and retry. Inspected landing,
  500px and game-selected screenshots. Signed-in gameplay and physical controller use were not checked.

New player-facing strings
- main/components/CoopRoomHub.vue:26 "Play with friends", :31 "You have a room to return to.", :32
  "Pick a game to host, or join with a room code.", :45 "Host a game", :59 "Join with a code", :81
  "Set up or join an Archipelago multiworld".
- main/composables/coop-room-mode.ts:3 "Host a game", :4 "Choose a game to see how friends can join you.",
  :8 "Manage your room or join a friend with a LAN room code."
- main/components/CoopOpenRooms.vue:8 "Available rooms", :26 "Couldn't refresh available rooms", :63 "View room".
- main/components/CoopHostGame.vue:14 and :22 "Search games", :21 and :209 "Game name", :31 "Search",
  :42 "Couldn't search games.", :56 "Matching games", :80 "Checking multiplayer support…", :87
  "Couldn't check multiplayer support.", :99 offline-only notice, :103 LAN or direct-IP question, :107
  own-copy room-code instruction, :113 online-menu instruction, :119 local-controller limitation, :123
  sharing instructions, :151 "Couldn't check Shared Play.", :176 "Host a LAN room", :177
  "Yes, try a LAN room", :187 "Set up Shared Play", :196 "Open Archipelago" and "Set up a multiworld".
- main/components/SharedPlayPanel.vue:164 "Return to shared game", :165 "Open Shared Play preview".
- main/pages/multiplayer.vue:238 and main/pages/bigpicture/multiplayer.vue:244 "Room code" accessibility labels.

## Drop App 7.0.2 version bump (2026-11-09)

Owner requested a version bump and will handle the push. Updated the four release version fields from
7.0.1 to 7.0.2 in src-tauri/tauri.conf.json, src-tauri/Cargo.toml, the drop-app entry in src-tauri/Cargo.lock,
and main/package.json. Followed docs/map/build-release.md. Parsed all four version fields and confirmed
Cargo metadata reports drop-app 7.0.2 with the pinned toolchain. Diff whitespace check passed. No build
or device run for this version-only change. No new player-facing strings. Changes are uncommitted on main.
