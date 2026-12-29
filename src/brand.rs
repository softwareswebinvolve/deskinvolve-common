//! What makes a DeskInvolve build: flavour, names, server and locked settings. Everything here is
//! a compile-time constant (see `build_brand.rs`), so neither a file, a command line, a link nor a
//! remote peer can change it.

use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Flavour {
    /// Runs on the client's computer. Can only be controlled.
    Support,
    /// Runs on our team's computers. Can only control others.
    Team,
}

const fn is_support(name: &str) -> bool {
    // build.rs allows only "support" and "team".
    name.as_bytes()[0] == b's'
}

pub const FLAVOUR: Flavour = if is_support(env!("BRAND_FLAVOUR")) {
    Flavour::Support
} else {
    Flavour::Team
};
pub const IS_SUPPORT: bool = matches!(FLAVOUR, Flavour::Support);
pub const IS_TEAM: bool = !IS_SUPPORT;

const fn pick(support: &'static str, team: &'static str) -> &'static str {
    if IS_SUPPORT {
        support
    } else {
        team
    }
}

/// Used unquoted in service, registry, folder and URL names: no spaces.
pub const APP_NAME: &str = pick("DeskInvolveSupport", "DeskInvolve");
pub const DISPLAY_NAME: &str = pick("DeskInvolve Support", "DeskInvolve");
pub const ORG: &str = "com.webinvolve";
pub const PUBLISHER: &str = "Webinvolve";
pub const WEBSITE: &str = "https://desk.webinvolve.com";
pub const SOURCE_URL: &str = "https://github.com/softwareswebinvolve/deskinvolve-app";

/// The only ID and relay server.
pub const SERVER: &str = "connect.webinvolve.com";
pub const SERVER_KEY: &str = env!("BRAND_SERVER_KEY");
pub const UPDATE_KEY: &str = env!("BRAND_UPDATE_KEY");

/// Shortest permanent password the Support app stores.
pub const MIN_PERMANENT_PASSWORD_LEN: usize = 16;
const GENERATED_PASSWORD_LEN: usize = 20;

/// A new permanent password for this PC: 20 characters of a 32-letter alphabet, 100 random bits.
pub fn generate_permanent_password() -> String {
    crate::config::Config::get_auto_password(GENERATED_PASSWORD_LEN)
}

fn settings(items: &[(&str, &str)]) -> HashMap<String, String> {
    items
        .iter()
        .map(|(k, v)| (k.to_string(), v.to_string()))
        .collect()
}

/// Settings nobody can change: they win over the config file, IPC, command line and UI.
pub(crate) fn locked_settings() -> HashMap<String, String> {
    settings(&[
        // Server and trust. Empty means: use the compiled-in values above.
        ("custom-rendezvous-server", ""),
        ("rendezvous-servers", ""),
        ("relay-server", ""),
        ("api-server", ""),
        ("key", ""),
        ("ice-servers", ""),
        ("allow-websocket", "N"),
        ("allow-insecure-tls-fallback", "N"),
        // A session is always visible.
        ("allow-hide-cm", "N"),
        // The controlling side cannot change this computer's settings.
        ("allow-remote-config-modification", "N"),
        // No listeners besides the registration with our server.
        ("direct-server", "N"),
        ("enable-lan-discovery", "N"),
        ("allow-auto-update", "N"),
    ])
}

pub(crate) fn locked_local_settings() -> HashMap<String, String> {
    settings(&[
        // Upstream's update check. Ours is in the app's `our_update` module.
        ("enable-check-update", "N"),
        ("allow-remote-cm-modification", "N"),
    ])
}

pub(crate) fn hard_settings() -> HashMap<String, String> {
    settings(&[
        ("conn-type", pick("incoming", "outgoing")),
        // Both need upstream's paid API server.
        ("disable-account", "Y"),
        ("disable-ab", "Y"),
    ])
}

pub(crate) fn builtin_settings() -> HashMap<String, String> {
    settings(&[
        ("hide-server-settings", "Y"),
        ("hide-websocket-settings", "Y"),
        ("hide-powered-by-me", "Y"),
        ("hide-help-cards", "Y"),
        ("hide-toolbar-switch-sides", "Y"),
        ("allow-deep-link-password", "N"),
        ("allow-deep-link-server-settings", "N"),
    ])
}

#[cfg(test)]
#[path = "../build_brand.rs"]
mod build_brand;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::{self, Config, Config2};

    use super::build_brand::{check, Inputs, DUMMY_SERVER_KEY, DUMMY_UPDATE_KEY};

    const KEY_A: &str = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=";
    const KEY_B: &str = "AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI=";

    fn inputs(flavour: &str, server: &str, update: &str) -> Inputs {
        let some = |s: &str| Some(s.to_owned()).filter(|s| !s.is_empty());
        Inputs {
            flavour: some(flavour),
            server_key: some(server),
            update_key: some(update),
            test_keys: false,
            release: true,
        }
    }

    #[test]
    fn build_needs_one_flavour() {
        assert!(check(&inputs("support", KEY_A, KEY_B)).is_ok());
        assert!(check(&inputs("team", KEY_A, KEY_B)).is_ok());
        for bad in ["", "both", "Support", "support,team"] {
            assert!(check(&inputs(bad, KEY_A, KEY_B)).is_err(), "{bad}");
        }
    }

    #[test]
    fn build_refuses_missing_foreign_and_dummy_keys() {
        let rustdesk = "OeVuKk5nlHiXp+APNn0Y3pC1Iwpwn44JGqrQCsWqmBw=";
        let zero = "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA=";
        for bad in ["", rustdesk, DUMMY_SERVER_KEY, DUMMY_UPDATE_KEY, zero, "abc", "*"] {
            assert!(check(&inputs("support", bad, KEY_B)).is_err(), "{bad}");
            assert!(check(&inputs("support", KEY_A, bad)).is_err(), "{bad}");
        }
        assert!(check(&inputs("support", KEY_A, KEY_A)).is_err());
    }

    #[test]
    fn dummy_keys_never_reach_a_release() {
        let mut i = inputs("team", "", "");
        i.test_keys = true;
        assert!(check(&i).is_err());
        i.release = false;
        assert_eq!(check(&i).unwrap().server_key, DUMMY_SERVER_KEY);
        i.server_key = Some(KEY_A.into());
        assert!(check(&i).is_err());
    }

    #[test]
    fn server_and_flavour_cannot_be_changed() {
        let _guard = config::tests::CONFIG_STATE_TEST_LOCK.lock().unwrap();
        assert_eq!(Config::get_rendezvous_servers(), vec![SERVER.to_owned()]);
        for (k, v) in [
            ("custom-rendezvous-server", "evil.example"),
            ("rendezvous-servers", "evil.example"),
            ("relay-server", "evil.example"),
            ("api-server", "http://evil.example"),
            ("key", "evil"),
            ("ice-servers", "stun:evil.example"),
        ] {
            Config::set_option(k.into(), v.into());
            assert_eq!(Config::get_option(k), "", "{k}");
            let all = HashMap::from([(k.to_owned(), v.to_owned())]);
            Config::set_options(all.clone());
            assert_eq!(Config::get_option(k), "", "{k}");
            // As if the user had edited the config file.
            let mut file = Config2::get();
            file.options = all;
            Config2::set(file);
            assert_eq!(Config::get_option(k), "", "{k}");
            assert_eq!(Config::get_options()[k], "", "{k}");
            Config::set_options(Default::default());
        }
        config::HARD_SETTINGS
            .write()
            .unwrap()
            .insert("conn-type".into(), "".into());
        *config::EXE_RENDEZVOUS_SERVER.write().unwrap() = "evil.example".into();
        assert_eq!(config::is_incoming_only(), IS_SUPPORT);
        assert_eq!(config::is_outgoing_only(), IS_TEAM);
        assert_eq!(Config::get_rendezvous_server(), format!("{SERVER}:21116"));
        assert_eq!(Config::get_rendezvous_servers(), vec![SERVER.to_owned()]);
        config::EXE_RENDEZVOUS_SERVER.write().unwrap().clear();
    }

    #[test]
    fn session_window_cannot_be_hidden() {
        let _guard = config::tests::CONFIG_STATE_TEST_LOCK.lock().unwrap();
        for (k, v) in [
            ("allow-hide-cm", "Y"),
            ("approve-mode", "password"),
            ("verification-method", "use-permanent-password"),
        ] {
            Config::set_option(k.into(), v.into());
        }
        assert!(!crate::password_security::hide_cm());
        assert_eq!(Config::get_option("allow-hide-cm"), "N");
        Config::set_option("approve-mode".into(), "".into());
        Config::set_option("verification-method".into(), "".into());
    }

    #[test]
    fn no_preset_password_and_no_weak_permanent_password() {
        let _guard = config::tests::CONFIG_STATE_TEST_LOCK.lock().unwrap();
        assert_eq!(
            Config::get_preset_password_storage_and_salt(),
            Default::default()
        );
        config::HARD_SETTINGS
            .write()
            .unwrap()
            .insert("password".into(), "preset".into());
        assert_eq!(
            Config::get_preset_password_storage_and_salt(),
            Default::default()
        );
        config::HARD_SETTINGS.write().unwrap().remove("password");

        assert!(!Config::set_permanent_password("123456"));
        assert!(!Config::set_permanent_password("fifteen-letters"));
        let (a, b) = (generate_permanent_password(), generate_permanent_password());
        assert_ne!(a, b);
        assert!(a.len() >= MIN_PERMANENT_PASSWORD_LEN);
        assert_eq!(Config::set_permanent_password(&a), IS_SUPPORT);
        assert!(Config::set_permanent_password(""));
    }
}
