//! Build-scoped resources for personal streaming and Shared Play experiments.
//! Release paths/ports stay compatible with installed clients. Debug builds
//! must not reuse release configuration, pairings or machine-wide receivers.

use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scope {
    Release,
    Development,
}

impl Scope {
    pub const fn current() -> Self {
        if cfg!(debug_assertions) {
            Self::Development
        } else {
            Self::Release
        }
    }

    pub const fn base_port(self) -> u16 {
        match self {
            Self::Release => 47989,
            Self::Development => 48989,
        }
    }

    pub const fn allows_foreign_runtime(self) -> bool {
        matches!(self, Self::Release)
    }

    pub fn sunshine_log_setting(self, config_dir: &Path) -> String {
        match self {
            Self::Release => String::new(),
            Self::Development => format!(
                "log_path = {}\n",
                config_dir
                    .join("sunshine.log")
                    .to_string_lossy()
                    .replace('\\', "/")
            ),
        }
    }

    pub const fn firewall_rules(self) -> &'static [(&'static str, &'static str, &'static str)] {
        match self {
            Self::Release => &[
                ("Drop Sunshine (TCP)", "TCP", "47984-48010"),
                ("Drop Sunshine (UDP)", "UDP", "47998-48010"),
            ],
            Self::Development => &[
                ("Drop Dev Sunshine (TCP)", "TCP", "48984-49010"),
                ("Drop Dev Sunshine (UDP)", "UDP", "48998-49010"),
            ],
        }
    }
}

pub(super) const BASE_PORT: u16 = Scope::current().base_port();
pub(super) const WEB_PORT: u16 = BASE_PORT + 1;

pub(super) fn tools_dir() -> PathBuf {
    database::db::DATA_ROOT_DIR.join("tools")
}

pub(super) fn sunshine_config_dir() -> PathBuf {
    database::db::DATA_ROOT_DIR.join("sunshine-config")
}

pub(super) fn moonlight_dir() -> PathBuf {
    tools_dir().join("moonlight")
}

pub(super) fn moonlight_profile_dir() -> PathBuf {
    database::db::DATA_ROOT_DIR.join("moonlight-profile")
}

/// Moonlight 6.1 detects portable mode from portable.dat in its working
/// directory before initializing QSettings, pairings, logs or caches.
/// https://github.com/moonlight-stream/moonlight-qt/blob/v6.1.0/app/main.cpp
pub(super) fn prepare_moonlight_profile(profile: &Path) -> Result<(), String> {
    std::fs::create_dir_all(profile)
        .map_err(|e| format!("Could not create the dev Moonlight profile: {e}"))?;
    // Do not truncate an existing marker; it may have been supplied by a user.
    match std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(profile.join("portable.dat"))
    {
        Ok(_) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {
            if profile.join("portable.dat").is_file() {
                Ok(())
            } else {
                Err("The dev Moonlight portable.dat marker must be a file.".to_string())
            }
        }
        Err(e) => Err(format!("Could not prepare the dev Moonlight profile: {e}")),
    }
}

pub(super) fn portable_moonlight_command(binary: &str, profile: &Path) -> Result<Command, String> {
    if binary.starts_with("flatpak:") {
        return Err(
            "Dev streaming needs its own native Moonlight copy, not the shared Flatpak instance."
                .to_string(),
        );
    }
    prepare_moonlight_profile(profile)?;
    let mut command = Command::new(binary);
    command.current_dir(profile);
    command.env("QML_DISK_CACHE_PATH", profile.join("qmlcache"));
    Ok(command)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn release_ports_and_rule_names_remain_compatible() {
        assert_eq!(Scope::Release.base_port(), 47989);
        assert_eq!(Scope::Release.firewall_rules()[0].0, "Drop Sunshine (TCP)");
        assert_eq!(Scope::Release.firewall_rules()[1].2, "47998-48010");
        assert!(Scope::Release.allows_foreign_runtime());
    }

    #[test]
    fn dev_and_release_port_families_and_rule_names_are_disjoint() {
        let release = Scope::Release;
        let dev = Scope::Development;
        // Sunshine derives HTTPS (-5) through RTSP (+21) from its base port.
        assert!(release.base_port() + 21 < dev.base_port() - 5);
        for (dev_name, _, dev_ports) in dev.firewall_rules() {
            assert!(
                release
                    .firewall_rules()
                    .iter()
                    .all(|(name, _, ports)| { name != dev_name && ports != dev_ports })
            );
        }
        assert!(!dev.allows_foreign_runtime());
    }

    #[test]
    fn dev_logs_are_explicit_without_changing_release_defaults() {
        let path = Path::new("dev profile").join("sunshine-config");
        assert!(Scope::Release.sunshine_log_setting(&path).is_empty());
        assert_eq!(
            Scope::Development.sunshine_log_setting(&path),
            "log_path = dev profile/sunshine-config/sunshine.log\n"
        );
    }

    #[test]
    fn all_streaming_state_uses_the_apps_selected_data_root() {
        let root = &database::db::DATA_ROOT_DIR;
        assert_eq!(tools_dir(), root.join("tools"));
        assert_eq!(sunshine_config_dir(), root.join("sunshine-config"));
        assert_eq!(moonlight_dir(), root.join("tools/moonlight"));
        assert_eq!(moonlight_profile_dir(), root.join("moonlight-profile"));
        if cfg!(debug_assertions) {
            assert_eq!(
                root.file_name().and_then(|s| s.to_str()),
                Some("drop-debug")
            );
        }
    }

    #[test]
    fn portable_profile_setup_is_idempotent_and_preserves_existing_state() {
        let temp = tempfile::tempdir().unwrap();
        let profile = temp.path().join("dev-receiver");
        prepare_moonlight_profile(&profile).unwrap();
        std::fs::write(profile.join("portable.dat"), "existing marker").unwrap();
        std::fs::write(profile.join("pairing-state.ini"), "existing pairing").unwrap();
        prepare_moonlight_profile(&profile).unwrap();
        assert_eq!(
            std::fs::read_to_string(profile.join("portable.dat")).unwrap(),
            "existing marker"
        );
        assert_eq!(
            std::fs::read_to_string(profile.join("pairing-state.ini")).unwrap(),
            "existing pairing"
        );
    }

    #[test]
    fn invalid_profile_or_marker_surfaces_an_error() {
        let temp = tempfile::tempdir().unwrap();
        let blocked = temp.path().join("not-a-directory");
        std::fs::write(&blocked, "keep me").unwrap();
        assert!(prepare_moonlight_profile(&blocked).is_err());
        let profile = temp.path().join("profile");
        std::fs::create_dir_all(profile.join("portable.dat")).unwrap();
        assert!(prepare_moonlight_profile(&profile).is_err());
        assert_eq!(std::fs::read_to_string(blocked).unwrap(), "keep me");
    }

    #[test]
    fn every_dev_receiver_command_selects_portable_state_before_startup() {
        let temp = tempfile::tempdir().unwrap();
        let profile = temp.path().join("profile with spaces");
        let command = portable_moonlight_command("Moonlight.exe", &profile).unwrap();
        assert_eq!(command.get_current_dir(), Some(profile.as_path()));
        assert_eq!(command.get_program(), "Moonlight.exe");
        assert!(profile.join("portable.dat").is_file());
        assert!(command.get_envs().any(|(key, value)| {
            key == "QML_DISK_CACHE_PATH" && value == Some(profile.join("qmlcache").as_os_str())
        }));
    }

    #[test]
    fn shared_flatpak_is_rejected_without_creating_a_profile() {
        let temp = tempfile::tempdir().unwrap();
        let profile = temp.path().join("unused");
        assert!(
            portable_moonlight_command("flatpak:com.moonlight_stream.Moonlight", &profile).is_err()
        );
        assert!(!profile.exists());
    }
}
