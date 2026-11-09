#![deny(unused_must_use)]
#![feature(nonpoison_mutex)]
#![feature(sync_nonpoison)]
#![deny(clippy::all)]

use std::{
    env, fs::File, io::Write, panic::PanicHookInfo, str::FromStr,
    sync::nonpoison::Mutex, time::SystemTime,
};

use ::client::{
    app_state::{AppState, SessionType, UmuState},
    app_status::AppStatus,
    autostart::sync_autostart_on_startup,
};
// Only used in the Linux UMU/Proton path (umu_state below). cfg-gated so there
// is no unused-import warning on Windows, and so clippy --fix (run on Windows)
// won't strip it again — doing so broke the Linux build.
#[cfg(target_os = "linux")]
use ::client::compat::UMU_LAUNCHER_EXECUTABLE;
use ::download_manager::DownloadManagerWrapper;
use ::games::scan::scan_install_dirs;
use ::games::status::reconcile_on_startup;
use ::process::{ProcessManagerWrapper, process_manager::ProcessManager};
use ::remote::{
    auth::{self, HandshakeRequestBody, HandshakeResponse, generate_authorization_header},
    cache::clear_cached_object,
    error::RemoteAccessError,
    fetch_object::fetch_object_wrapper,
    server_proto::handle_server_proto_wrapper,
    utils::{DROP_APP_HANDLE, DROP_CLIENT_ASYNC},
};
use database::{
    DatabaseInterface, borrow_db_checked, borrow_db_mut_checked, db::DATA_ROOT_DIR,
};
use log::{LevelFilter, debug, error, info, warn};
use log4rs::{
    Config,
    append::{
        console::ConsoleAppender,
        rolling_file::{
            RollingFileAppender,
            policy::compound::{
                CompoundPolicy, roll::fixed_window::FixedWindowRoller, trigger::size::SizeTrigger,
            },
        },
    },
    config::{Appender, Root},
    encode::pattern::PatternEncoder,
};
use tauri::{
    AppHandle, LogicalPosition, LogicalSize, Manager, RunEvent, WebviewBuilder, WebviewUrl,
    WindowBuilder, WindowEvent,
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::TrayIconBuilder,
};
use tauri_plugin_deep_link::DeepLinkExt;
use tauri_plugin_dialog::DialogExt;
use url::Url;
use utils::app_emit;

mod addons;
mod client;
mod collections;
mod compat;
mod download_manager;
mod downloads;
mod emulators;
mod games;
mod host_devices;
mod process;
mod remote;
mod save_scope_migration;
mod scheduler;
mod settings;
mod streaming;
mod shared_play;
mod updates;
mod zerotier;

use client::*;
use compat::*;
use download_manager::*;
use downloads::*;
use emulators::*;
use games::*;
use process::*;
use remote::*;
use settings::*;
use streaming::*;
use zerotier::*;

use crate::scheduler::scheduler_task;

/// Roll `drop.log` at 8 MiB. Big enough to hold a long session with a download
/// in it, small enough that a bug report attaches in seconds.
const LOG_FILE_MAX_BYTES: u64 = 8 * 1024 * 1024;

/// How many rolled logs to keep beside the live one, so `drop.log` plus the
/// archive can never exceed roughly 32 MiB. Appending forever produced a 60 MB
/// file that had been growing since April, and every retry line in it is a
/// synchronous write from a request path.
const LOG_FILE_ARCHIVE_COUNT: u32 = 3;

async fn setup(handle: AppHandle) -> AppState {
    let log_path = DATA_ROOT_DIR.join("drop.log");
    // `{}` is the archive index: drop.1.log is the most recent roll.
    let roller_pattern = DATA_ROOT_DIR.join("drop.{}.log");
    let roller = FixedWindowRoller::builder()
        .build(&roller_pattern.to_string_lossy(), LOG_FILE_ARCHIVE_COUNT)
        .expect("Failed to build log roller");
    let policy = CompoundPolicy::new(
        Box::new(SizeTrigger::new(LOG_FILE_MAX_BYTES)),
        Box::new(roller),
    );

    let logfile = RollingFileAppender::builder()
        .encoder(Box::new(PatternEncoder::new(
            "{d} | {l} | {f}:{L} - {m}{n}",
        )))
        // Append across restarts so a crash + relaunch doesn't wipe the
        // evidence. Users (and devs) need to be able to look at the prior
        // session's tail when triaging "what just happened?" reports.
        .append(true)
        .build(&log_path, Box::new(policy))
        .expect("Failed to setup logfile");

    let console = ConsoleAppender::builder()
        .encoder(Box::new(PatternEncoder::new(
            "{d} | {h({l})} | {f}:{L} - {m}{n}",
        )))
        .build();

    let log_level = env::var("RUST_LOG").unwrap_or(String::from("Info"));

    let config = Config::builder()
        .appenders(vec![
            Appender::builder().build("logfile", Box::new(logfile)),
            Appender::builder().build("console", Box::new(console)),
        ])
        .build(
            Root::builder()
                .appenders(vec!["logfile", "console"])
                .build(LevelFilter::from_str(&log_level).expect("Invalid log level")),
        )
        .expect("Failed to build config");

    log4rs::init_config(config).expect("Failed to initialise log4rs");

    ProcessManagerWrapper::init(handle.clone());
    DownloadManagerWrapper::init(handle.clone());

    // Gamepad input is now handled via the Web Gamepad API in the Vue
    // frontend (composables/gamepad.ts) because gilrs's WGI backend on
    // Windows intermittently fails to deliver input for HID controllers.
    // ::process::gamepad::start_polling(handle.clone());

    // Initialize the global database before anything else touches it. A failure
    // here used to panic before any window existed: the app "opened and closed
    // instantly" with no explanation. Show the player what happened, then exit —
    // without a database nothing else can run.
    let db = match DatabaseInterface::initialize() {
        Ok(db) => db,
        Err(e) => {
            error!("failed to initialize the local database: {e}");
            let _ = handle
                .dialog()
                .message(format!(
                    "Drop could not start because its local database could not be opened or created.\n\n{e}\n\nCheck that there is space on the disk and that Drop can write to its data folder, then try again."
                ))
                .title("Drop could not start")
                .show(|_| {});
            std::process::exit(1);
        }
    };
    let is_set_up = db.database_is_set_up();

    #[cfg(not(target_os = "linux"))]
    let umu_state = UmuState::NotNeeded;

    #[cfg(target_os = "linux")]
    let umu_state = match UMU_LAUNCHER_EXECUTABLE.is_some() {
        true => UmuState::Installed,
        false => UmuState::NotInstalled,
    };

    let session_type = SessionType::detect();
    info!("detected session type: {:?}", session_type);

    // State the auth situation once per launch. A device with a server URL but
    // no credentials used to panic on the first authenticated request, and the
    // log gave no hint why: it ended at "initialized drop client" and the only
    // evidence was a crash file. Anyone triaging a startup report should be
    // able to see this from the log alone.
    {
        let db = borrow_db_checked();
        let has_url = !db.base_url.is_empty();
        match (has_url, db.auth.is_some()) {
            (_, true) => info!("[AUTH] signed in"),
            (true, false) => warn!(
                "[AUTH] a server is configured but this device has no credentials; \
                 authenticated requests will fail until it is paired again"
            ),
            (false, false) => info!("[AUTH] not set up yet (no server configured)"),
        }
    }

    // Repair impossible / stuck game states left by a prior crash BEFORE the
    // disk scan runs. The transient-status map is `#[serde(skip)]`, so a
    // crash mid-`Validating`/`Downloading`/`Uninstalling` already drops the
    // transient layer on load — what reconciliation fixes is the *persistent*
    // status disagreeing with the filesystem (e.g. a half-finished uninstall
    // that deleted files but left the directory, or a vanished install dir).
    // In-place updates swap files with launches held off; the process
    // manager lives in this crate's dependency graph above `games`, so the
    // gate is handed down from here.
    ::games::downloads::update::set_launch_gate(Box::new(|game_ids, f| {
        let process_manager = ::process::PROCESS_MANAGER.lock();
        f(game_ids.iter().any(|id| process_manager.is_game_active(id)));
    }));
    // Finish or undo an update commit a crash interrupted, BEFORE the
    // reconcile below: mid-commit an install's `.dropdata` can sit in the
    // staging folder, which the reconcile would read as a broken install.
    ::games::downloads::update::recover_all_at_startup();

    {
        let mut db_handle = borrow_db_mut_checked();
        reconcile_on_startup(&mut db_handle);
        // Belt-and-braces: clear any game still flagged `Running`. The
        // transient map is `#[serde(skip)]` so this is normally empty, but a
        // future change that accidentally persists it must not leave a game
        // un-launchable (stuck `Running`) forever.
        ProcessManager::reconcile_running_processes(&mut db_handle);
    }

    scan_install_dirs();

    if !is_set_up {
        return AppState {
            status: AppStatus::NotConfigured,
            user: None,
            umu_state,
            session_type,
        };
    }

    debug!("database is set up");

    let (app_status, user) = auth::setup().await;

    // Bring this device's save state into per-user directories, now that we
    // know who is signed in. No-op when it has already run, and deferred (not
    // skipped) when nobody is signed in.
    save_scope_migration::run();

    // Note: games whose install directory has vanished are already handled
    // by `reconcile_on_startup` above (it demotes them to `Remote`), so the
    // old ad-hoc missing-games sweep here has been removed.

    debug!("finished setup!");

    // Sync autostart state
    if let Err(e) = sync_autostart_on_startup(&handle) {
        warn!("failed to sync autostart state: {e}");
    }

    // Drain any playtime stops that failed to reach the server last time
    // (network out at exit, force-quit before the async stop task finished,
    // etc). Gated on signed-in status because the requests will 401 without
    // auth — if we're signed out we leave the queue intact for next launch.
    // Spawned async so a slow drain doesn't delay the rest of app startup.
    if matches!(
        app_status,
        AppStatus::SignedIn | AppStatus::SignedInNeedsReauth
    ) {
        tauri::async_runtime::spawn(async {
            let (succ, fail) = ::remote::playtime::drain_pending_stops().await;
            if succ + fail > 0 {
                info!("playtime stop queue drained: {succ} ok, {fail} deferred");
            }
        });
    }

    // Restore the download queue from disk so a crash mid-queue doesn't
    // wipe what the user had pending. Only run when fully signed in —
    // `GameDownloadAgent::new` fetches manifests over authenticated HTTPS
    // and would fail across every entry otherwise. NeedsReauth is treated
    // as "not yet usable" rather than retrying every restart and failing.
    if matches!(app_status, AppStatus::SignedIn) {
        tauri::async_runtime::spawn(async {
            crate::downloads::restore_pending_queue().await;
        });
    }

    AppState {
        status: app_status,
        user,
        umu_state,
        session_type,
    }
}

pub fn custom_panic_handler(e: &PanicHookInfo) -> Option<()> {
    let crash_file = DATA_ROOT_DIR.join(format!(
        "crash-{}.log",
        SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .ok()?
            .as_secs()
    ));
    let mut file = File::create_new(crash_file).ok()?;
    file.write_all(format!("Drop crashed with the following panic:\n{e}").as_bytes())
        .ok()?;
    drop(file);

    Some(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // let global_span = span!(Level::TRACE, "global_span");
    // let _enter = global_span.enter();

    // Workaround for WebKitGTK EGL crash on SteamOS / non-standard GPU drivers.
    // The bundled WebKitGTK in AppImages can fail with "Could not create default
    // EGL display: EGL_BAD_PARAMETER" — disabling the DMA-BUF renderer forces a
    // fallback that works on Steam Deck and other embedded Linux systems.
    // SAFETY: Called at the very start of main, before any threads are spawned,
    // so there are no concurrent readers of the environment.
    #[cfg(target_os = "linux")]
    {
        if env::var("WEBKIT_DISABLE_DMABUF_RENDERER").is_err() {
            unsafe { env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1") };
        }
    }

    std::panic::set_hook(Box::new(|e| {
        let _ = custom_panic_handler(e);
        println!("{e}");
    }));

    let mut builder = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_os::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_dialog::init());

    #[cfg(desktop)]
    #[allow(unused_variables)]
    {
        builder = builder.plugin(tauri_plugin_single_instance::init(|app, argv, _cwd| {
            // Warm start: when Drop is already running, the OS hands the
            // `drop://handshake/...` deep link to this *second* instance's argv
            // (Windows/Linux) and routes it here. Forward it the same way
            // on_open_url does, or the primary auth path silently no-ops.
            for arg in &argv {
                let Some(rest) = arg.strip_prefix("drop://handshake") else {
                    continue;
                };
                // recieve_handshake wants just the path (drop any query/fragment).
                let path = rest.split(['?', '#']).next().unwrap_or("").to_string();
                tauri::async_runtime::spawn(recieve_handshake(app.clone(), path));
                break;
            }
        }));
    }

    let app = builder
        .plugin(tauri_plugin_deep_link::init())
        .invoke_handler(tauri::generate_handler![
            // Core utils
            fetch_state,
            quit,
            fetch_system_data,
            collect_bug_report_diagnostics,
            collect_bug_report_logs,
            collect_bug_report_log_file,
            open_log_folder,
            open_steam_keyboard,
            // User utils
            update_settings,
            fetch_settings,
            ra_store_credentials,
            ra_refresh_credentials,
            ra_clear_credentials,
            // Auth
            auth_initiate,
            auth_initiate_code,
            retry_connect,
            refresh_user,
            manual_recieve_handshake,
            sign_out,
            // Remote
            use_remote,
            gen_drop_url,
            fetch_drop_object,
            check_online,
            rename_client,
            ::remote::web_upload::upload_user_image,
            addons::addon_install_save,
            addons::addon_check_in,
            addons::addon_local_state,
            addons::addon_preflight,
            shared_play::shared_play_preview_available,
            shared_play::shared_play_panel,
            shared_play::shared_play_host,
            shared_play::shared_play_invite,
            shared_play::shared_play_remove,
            shared_play::shared_play_decline,
            shared_play::shared_play_join,
            shared_play::shared_play_stop,
            // Library
            fetch_library,
            fetch_game,
            add_download_dir,
            delete_download_dir,
            open_download_dir,
            get_defender_status,
            add_defender_exclusions,
            fetch_download_dir_stats,
            fetch_game_status,
            fetch_game_installs,
            fetch_game_statuses,
            fetch_game_version_options,
            fetch_game_mods,
            update_game_configuration,
            configure_game_emulator,
            open_game_install_dir,
            list_installed_emulators,
            open_emulator_cores_dir,
            get_install_size,
            list_game_saves,
            delete_game_save,
            read_save_file,
            write_save_file,
            read_pc_save_file,
            write_pc_save_file,
            restore_pc_cloud_save,
            list_cloud_saves,
            list_cloud_save_summaries,
            cloud_save_quota,
            download_cloud_save,
            delete_cloud_save,
            list_cloud_save_revisions,
            restore_cloud_save_revision,
            sync_game_saves_now,
            backup_saves,
            scan_local_game_saves,
            game_save_coverage,
            list_pc_game_saves,
            backup_pc_game_saves,
            restore_pc_game_saves,
            has_pc_save_backup,
            check_ludusavi,
            install_ludusavi,
            check_ra_rom_hash,
            clear_local_achievements,
            fetch_achievement_tracking,
            retry_achievement_tracking,
            preview_achievement_popup,
            clear_all_local_achievements,
            // Downloads
            download_game,
            download_mod,
            // In-place updates
            updates::check_for_updates,
            updates::plan_game_update,
            updates::apply_game_update,
            updates::recover_game_update,
            resume_download,
            move_download_in_queue,
            pause_downloads,
            resume_downloads,
            cancel_game,
            uninstall_game,
            uninstall_mod,
            list_installed_mods,
            mod_parent_platform,
            scan_game_executables,
            // Processes
            launch_game,
            kill_game,
            resolve_save_conflicts,
            toggle_autostart,
            get_autostart_enabled,
            open_process_logs,
            read_latest_launch_log,
            get_launch_options,
            install_redists,
            list_gamepads,
            // Compatibility testing
            start_compat_test,
            confirm_compat_render,
            fetch_next_compat_work,
            detect_package_format,
            detect_removable_storage,
            #[cfg(target_os = "linux")]
            ::process::compat::fetch_proton_paths,
            #[cfg(target_os = "linux")]
            ::process::compat::add_proton_layer,
            #[cfg(target_os = "linux")]
            ::process::compat::remove_proton_layer,
            #[cfg(target_os = "linux")]
            ::process::compat::set_default,
            #[cfg(target_os = "linux")]
            ::process::compat::clear_default_proton,
            #[cfg(target_os = "linux")]
            ::process::compat::diagnose_launch_environment,
            #[cfg(target_os = "linux")]
            ::process::compat::install_umu,
            // Streaming (Sunshine)
            check_sunshine,
            install_sunshine,
            repair_sunshine,
            sunshine_status,
            start_sunshine,
            stop_sunshine,
            sunshine_send_pin,
            sunshine_list_apps,
            sunshine_register_game,
            sunshine_list_clients,
            sunshine_unpair_client,
            sunshine_reset_credentials,
            sunshine_list_displays,
            sunshine_list_audio_sinks,
            sunshine_is_foreign,
            sunshine_configure_firewall,
            sunshine_firewall_status,
            // Streaming sessions (server-side, JWT auth)
            streaming_create_session,
            streaming_mark_ready,
            streaming_stop_session,
            stop_all_host_sessions,
            streaming_heartbeat,
            streaming_list_sessions,
            streaming_get_connection_info,
            launch_moonlight,
            kill_moonlight,
            watch_moonlight_session,
            streaming_request_stream,
            list_devices,
            request_remote_install,
            sync_installed_games,
            // ZeroTier co-op rooms
            zerotier_status,
            zerotier_prepare,
            zerotier_join,
            zerotier_leave,
            zerotier_stop,
            zerotier_network_ip,
            room_host,
            room_join,
            room_leave,
            room_members,
            room_browse,
            room_mine,
            room_resume,
            ap_session_create,
            ap_session_join,
            ap_session_get,
            ap_session_list,
            ap_web_host,
            ap_yaml_upload,
            ap_connect_set,
            ap_bundle_save,
            ap_session_leave,
            ap_session_forget
        ])
        .plugin(tauri_plugin_shell::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--minimize"]),
        ))
        .setup(|app| {
            let handle = app.handle().clone();

            // Per-launch compat reporting: every game exit emits
            // `game_launch_outcome`; this turns each into a telemetry POST.
            crate::compat::register_launch_telemetry(&handle);

            // Keep the server's idea of what this device has installed in step
            // with reality. Without this it is only ever written once per app
            // start, so another device is told to stream a game this one
            // uninstalled hours ago.
            crate::streaming::register_installed_sync(&handle);

            tauri::async_runtime::block_on(async move {
                let state = setup(handle.clone()).await;
                info!("initialized drop client");

                // Start background poller for incoming stream requests
                streaming::spawn_stream_request_poller();
                ::remote::achievements::tracking::start_worker();

                // Clean up ZeroTier networks orphaned by a previous run before
                // any new co-op join (prevents the duplicate-IP / 169.254
                // link-local adapter pileup), keeping any room or Archipelago
                // session the server says this device can still rejoin. No-op if
                // ZeroTier isn't running, we've never joined through Drop, or
                // the server can't be asked.
                tokio::spawn(async {
                    crate::zerotier::startup_cleanup().await;
                });

                // Sync installed games to server (fire and forget, only if authenticated)
                tokio::spawn(async {
                    tokio::time::sleep(std::time::Duration::from_secs(5)).await;
                    // Skip if not logged in (e.g. fresh install / DB cleared)
                    {
                        let db = borrow_db_checked();
                        if db.auth.is_none() || db.base_url.is_empty() {
                            return;
                        }
                    }
                    if let Err(e) = streaming::sync_installed_games().await {
                        log::warn!("Failed to sync installed games on startup: {e}");
                    }
                });

                let is_gamescope = state.session_type == SessionType::Gamescope;
                let is_deck_hw = state.session_type.is_steam_deck_hardware();
                app.manage(Mutex::new(state));

                let global_app_handle = handle;
                {
                    let mut app_handle_lock = DROP_APP_HANDLE.lock().await;
                    app_handle_lock.replace(global_app_handle);
                };

                {
                    use tauri_plugin_deep_link::DeepLinkExt;
                    let _ = app.deep_link().register_all();
                    debug!("registered all pre-defined deep links");
                }

                let handle = app.handle().clone();

                // In Gamescope on Deck hardware, primary_monitor() can
                // report the compositor's output resolution (1080p/4K when
                // docked) rather than the internal 1280x800 render target
                // gamescope actually hands to the client, which leaves the
                // webview rendering at the wrong size. Force native Deck
                // dimensions in that case. For non-Deck handhelds under
                // gamescope, keep the monitor query.
                let (width, height) = if is_gamescope {
                    if is_deck_hw {
                        info!("[STARTUP] Steam Deck hardware under gamescope — forcing 1280x800");
                        (1280.0, 800.0)
                    } else {
                        match handle.primary_monitor() {
                            Ok(Some(monitor)) => {
                                let size = monitor.size();
                                let scale = monitor.scale_factor().max(f64::EPSILON);
                                let logical_w = size.width as f64 / scale;
                                let logical_h = size.height as f64 / scale;
                                info!(
                                    "[STARTUP] Gamescope monitor: physical {}x{} @ scale {:.2} \
                                     → logical {:.0}x{:.0}",
                                    size.width, size.height, scale, logical_w, logical_h
                                );
                                (logical_w, logical_h)
                            }
                            other => {
                                warn!(
                                    "[STARTUP] Gamescope: couldn't read primary monitor ({other:?}), \
                                     falling back to 1280x800"
                                );
                                (1280.0, 800.0)
                            }
                        }
                    }
                } else {
                    (1536.0, 864.0)
                };

                let mut window_builder = WindowBuilder::new(&handle, "main")
                    .title("Drop Desktop App")
                    .min_inner_size(1000.0, 500.0)
                    .inner_size(width, height)
                    .resizable(true);

                // In Gamescope, go fullscreen and skip window decorations/shadow
                // (Gamescope handles the compositor chrome). On Deck hardware,
                // skip explicit fullscreen — gamescope already presents the
                // window at its internal 1280x800 render target and toggling
                // fullscreen makes it stretch to the compositor output size
                // (1080p/4K when docked), which is the wrong render target.
                if is_gamescope {
                    if is_deck_hw {
                        window_builder = window_builder
                            .decorations(false)
                            .shadow(false);
                    } else {
                        window_builder = window_builder
                            .fullscreen(true)
                            .decorations(false)
                            .shadow(false);
                    }
                } else {
                    window_builder = window_builder
                        .decorations(false)
                        .shadow(true);
                }

                let main_window = window_builder
                    .build()
                    .expect("failed to build main window");

                // On Gamescope, the fullscreen window ends up at the compositor
                // resolution (which may differ from what we passed as
                // inner_size because the compositor enforces its own size).
                // Read the window's actual inner size back so the webview
                // starts at the real display size — otherwise `.auto_resize()`
                // has to chase the window on first paint and the UI renders at
                // the wrong resolution for the first frame (and sometimes
                // permanently, on Wayland compositors that batch resize events
                // before the webview attaches).
                // For Deck hardware under gamescope we trust our hardcoded
                // 1280x800 — the compositor may report a larger logical size
                // (matching the external display when docked) but the actual
                // render target gamescope hands us is always 1280x800.
                // For non-Deck handhelds / desktop gamescope, use the
                // compositor-reported size so we match the real output.
                let (webview_w, webview_h) = if is_gamescope && !is_deck_hw {
                    match main_window.inner_size() {
                        Ok(phys) => {
                            let scale = main_window.scale_factor().unwrap_or(1.0).max(f64::EPSILON);
                            let w = phys.width as f64 / scale;
                            let h = phys.height as f64 / scale;
                            info!(
                                "[STARTUP] Gamescope window actual size: physical {}x{} @ scale {:.2} \
                                 → logical {:.0}x{:.0}",
                                phys.width, phys.height, scale, w, h
                            );
                            (w, h)
                        }
                        Err(e) => {
                            warn!("[STARTUP] Couldn't read window inner size ({e}), using requested {width}x{height}");
                            (width, height)
                        }
                    }
                } else {
                    (width, height)
                };

                main_window
                    .add_child(
                        WebviewBuilder::new("frontend", WebviewUrl::App("main".into()))
                            .auto_resize(),
                        LogicalPosition::new(0., 0.),
                        LogicalSize::new(webview_w, webview_h),
                    )
                    .expect("failed to create frontend webview");

                app.deep_link().on_open_url(move |event| {
                    debug!("handling drop:// url");
                    let binding = event.urls();
                    let url = match binding.first() {
                        Some(url) => url,
                        None => {
                            warn!("No value recieved from deep link. Is this a drop server?");
                            return;
                        }
                    };
                    if let Some("handshake") = url.host_str() {
                        let path = url.path().to_string();
                        tauri::async_runtime::spawn(recieve_handshake(
                            handle.clone(),
                            path,
                        ));
                    }
                });
                let open_menu_item = MenuItem::with_id(app, "open", "Open", true, None::<&str>)
                    .expect("Failed to generate open menu item");

                let sep = PredefinedMenuItem::separator(app)
                    .expect("Failed to generate menu separator item");

                let quit_menu_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)
                    .expect("Failed to generate quit menu item");

                let menu = Menu::with_items(
                    app,
                    &[
                        &open_menu_item,
                        &sep,
                        &quit_menu_item,
                    ],
                )
                .expect("Failed to generate menu");

                run_on_tray(|| {
                    TrayIconBuilder::new()
                        .icon(
                            app.default_window_icon()
                                .expect("Failed to get default window icon")
                                .clone(),
                        )
                        .menu(&menu)
                        .on_menu_event(|app, event| match event.id.as_ref() {
                            "open" => {
                                // "frontend" is a child WEBVIEW inside the
                                // "main" WINDOW, so it never appears in
                                // webview_windows() — the old lookup was
                                // always None and .expect() panicked on
                                // every Open click. The close handler hides
                                // the "main" window, so restore that window
                                // here, and never panic on a lookup miss.
                                let windows = app.windows();
                                if let Some(window) = windows.get("main") {
                                    let _ = window.show();
                                    let _ = window.unminimize();
                                    let _ = window.set_focus();
                                } else {
                                    warn!("tray open: no \"main\" window to restore");
                                }
                            }
                            "quit" => {
                                // Route through cleanup_and_exit instead of
                                // app.exit(0) directly. The old path left
                                // active chunk downloads with open sockets
                                // and file handles when Tauri started
                                // tearing down the runtime — on Windows
                                // that can leave the process pinned in
                                // kernel-mode I/O waits, so Task Manager
                                // End Task is unable to terminate it and
                                // the user has to reboot.
                                let app = app.clone();
                                tauri::async_runtime::spawn(async move {
                                    crate::client::cleanup_and_exit(&app).await;
                                });
                            }

                            _ => {
                                warn!("menu event not handled: {:?}", event.id);
                            }
                        })
                        .build(app)
                        .expect("error while setting up tray menu");
                });

                {
                    let mut db_handle = borrow_db_mut_checked();
                    if let Some(original) = db_handle.prev_database.take() {
                        let canonicalised = match original.canonicalize() {
                            Ok(o) => o,
                            Err(_) => original,
                        };
                        warn!(
                            "Database corrupted. Original file at {}",
                            canonicalised.display()
                        );
                        app.dialog()
                            .message(format!(
                                "Database corrupted. A copy has been saved at: {}",
                                canonicalised.display()
                            ))
                            .title("Database corrupted")
                            .show(|_| {});
                    }
                }

                tokio::spawn(async move { scheduler_task().await });
            });

            Ok(())
        })
        .register_asynchronous_uri_scheme_protocol("object", move |_ctx, request, responder| {
            tauri::async_runtime::spawn(async move {
                fetch_object_wrapper(request, responder).await;
            });
        })
        .register_asynchronous_uri_scheme_protocol("server", |_ctx, request, responder| {
            tauri::async_runtime::spawn(async move {
                handle_server_proto_wrapper(request, responder).await;
            });
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                run_on_tray(|| {
                    window.hide().expect("Failed to close window in tray");
                    api.prevent_close();
                });
            }
        })
        .build(tauri::generate_context!())
        .expect("error while running tauri application");

    app.run(|_app_handle, event| {
        if let RunEvent::ExitRequested { code, api, .. } = event {
            run_on_tray(|| {
                if code.is_none() {
                    api.prevent_exit();
                }
            });
        }
    });
}

fn run_on_tray<T: FnOnce()>(f: T) {
    if match std::env::var("NO_TRAY_ICON") {
        Ok(s) => s.to_lowercase() != "true",
        Err(_) => true,
    } {
        (f)();
    }
}

// TODO: Refactor
pub async fn recieve_handshake(app: AppHandle, path: String) {
    // Tell the app we're processing
    app_emit!(&app, "auth/processing", ());

    let handshake_result = recieve_handshake_logic(&app, path).await;
    if let Err(e) = handshake_result {
        warn!("error with authentication: {e}");
        app_emit!(&app, "auth/failed", e.to_string());
        return;
    }

    let app_state = app.state::<Mutex<AppState>>();

    let (app_status, user) = auth::setup().await;

    let mut state_lock = app_state.lock();

    state_lock.status = app_status;
    state_lock.user = user;

    let _ = clear_cached_object("collections");
    let _ = clear_cached_object("library");

    drop(state_lock);

    // A sign-in is the other moment the save-scope migration can finally run:
    // it does nothing while signed out, so the first launch after an update
    // may well have deferred it.
    save_scope_migration::run();

    // Playtime queued for this account (perhaps while another one was
    // signed in) is only ever sent while it is signed in, so a sign-in is
    // the moment to send it, not the next app start.
    if matches!(app_status, AppStatus::SignedIn) {
        tauri::async_runtime::spawn(async {
            let (succ, fail) = ::remote::playtime::drain_pending_stops().await;
            if succ + fail > 0 {
                info!("playtime queue drained after sign-in: {succ} ok, {fail} deferred");
            }
        });
    }

    app_emit!(&app, "auth/finished", ());
}

// TODO: Refactor
async fn recieve_handshake_logic(app: &AppHandle, path: String) -> Result<(), RemoteAccessError> {
    let path_chunks: Vec<&str> = path.split('/').collect();
    if path_chunks.len() != 3 {
        app_emit!(app, "auth/failed", ());
        return Err(RemoteAccessError::HandshakeFailed(
            "failed to parse token".to_string(),
        ));
    }

    let base_url = {
        let handle = borrow_db_checked();
        Url::parse(handle.base_url.as_str())?
    };

    let client_id = path_chunks.get(1).ok_or_else(|| {
        RemoteAccessError::HandshakeFailed("missing client id in handshake path".to_string())
    })?;
    let token = path_chunks.get(2).ok_or_else(|| {
        RemoteAccessError::HandshakeFailed("missing token in handshake path".to_string())
    })?;
    // Client id and token are opaque identifiers issued by the server. Reject
    // anything with structural characters so a malformed deep link can't be
    // coerced into something weirder downstream.
    let is_token_char = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    if client_id.is_empty() || !client_id.chars().all(is_token_char) {
        return Err(RemoteAccessError::HandshakeFailed(
            "invalid client id in handshake path".to_string(),
        ));
    }
    if token.is_empty() || !token.chars().all(is_token_char) {
        return Err(RemoteAccessError::HandshakeFailed(
            "invalid token in handshake path".to_string(),
        ));
    }
    let body = HandshakeRequestBody::new((*client_id).to_string(), (*token).to_string());

    let endpoint = base_url.join("/api/v1/client/auth/handshake")?;
    let client = DROP_CLIENT_ASYNC.clone();
    let response = client.post(endpoint).json(&body).send().await?;
    debug!("handshake responsded with {}", response.status().as_u16());
    if !response.status().is_success() {
        return Err(RemoteAccessError::InvalidResponse(response.json().await?));
    }
    let response_struct: HandshakeResponse = response.json().await?;

    {
        let mut handle = borrow_db_mut_checked();
        handle.auth = Some(response_struct.into());
    }

    let web_token = {
        let header = generate_authorization_header()?;
        let token = client
            .post(base_url.join("/api/v1/client/user/webtoken")?)
            .header("Authorization", header)
            .send()
            .await?;

        token.text().await?
    };
    let mut handle = borrow_db_mut_checked();
    if let Some(auth) = handle.auth.as_mut() {
        auth.web_token = Some(web_token);
    } else {
        warn!("Auth not initialized when setting web token");
    }

    Ok(())
}
