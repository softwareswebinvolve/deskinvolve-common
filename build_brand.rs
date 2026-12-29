//! Build-time identity checks. A DeskInvolve build has exactly one flavour and one server key, so
//! that no built app can be turned into the other flavour or pointed at another server.
//!
//! - `DESKINVOLVE_FLAVOUR`: `support` or `team`.
//! - `DESKINVOLVE_SERVER_KEY`: public key of our server (`id_ed25519.pub`).
//! - `DESKINVOLVE_UPDATE_KEY`: public half of the offline key that signs the update file.
//! - `DESKINVOLVE_TEST_KEYS=1`: use the marked dummy keys instead. Refused by release builds.

const RUSTDESK_SERVER_KEY: &str = "OeVuKk5nlHiXp+APNn0Y3pC1Iwpwn44JGqrQCsWqmBw=";
/// base64 of "DESKINVOLVE-DUMMY-KEY-TESTS-ONLY"
pub const DUMMY_SERVER_KEY: &str = "REVTS0lOVk9MVkUtRFVNTVktS0VZLVRFU1RTLU9OTFk=";
/// Public half of the seed "DESKINVOLVE-DUMMY-UPDATE-SEED-01", used by the update tests.
pub const DUMMY_UPDATE_KEY: &str = "rI4+0sdhmCLfxdy5JLLNw/CXH1mwB69YZkoFPLdMh1w=";

pub struct Inputs {
    pub flavour: Option<String>,
    pub server_key: Option<String>,
    pub update_key: Option<String>,
    pub test_keys: bool,
    pub release: bool,
}

#[derive(Debug, PartialEq)]
pub struct Brand {
    pub flavour: String,
    pub server_key: String,
    pub update_key: String,
}

fn is_public_key(key: &str) -> bool {
    // 32 bytes in padded base64: 43 characters and one '='.
    key.len() == 44
        && key.ends_with('=')
        && key[..43]
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/')
        && !key[..43].bytes().all(|b| b == b'A')
}

fn check_key(name: &str, value: Option<String>, dummy: &str, i: &Inputs) -> Result<String, String> {
    let value = value.unwrap_or_default().trim().to_owned();
    if i.test_keys {
        if i.release {
            return Err("DESKINVOLVE_TEST_KEYS is not allowed in a release build".into());
        }
        if !value.is_empty() {
            return Err(format!("set either {name} or DESKINVOLVE_TEST_KEYS, not both"));
        }
        return Ok(dummy.into());
    }
    if value.is_empty() {
        return Err(format!("{name} is not set"));
    }
    if value == RUSTDESK_SERVER_KEY {
        return Err(format!("{name} is RustDesk's own key"));
    }
    if value == DUMMY_SERVER_KEY || value == DUMMY_UPDATE_KEY {
        return Err(format!("{name} is the dummy test key"));
    }
    if !is_public_key(&value) {
        return Err(format!("{name} is not a base64 public key of 32 bytes"));
    }
    Ok(value)
}

pub fn check(i: &Inputs) -> Result<Brand, String> {
    let flavour = match i.flavour.as_deref() {
        Some(f @ ("support" | "team")) => f.to_owned(),
        Some(f) if !f.is_empty() => {
            return Err(format!("DESKINVOLVE_FLAVOUR is '{f}', expected 'support' or 'team'"))
        }
        _ => return Err("DESKINVOLVE_FLAVOUR is not set: use 'support' or 'team'".into()),
    };
    let server_key = check_key(
        "DESKINVOLVE_SERVER_KEY",
        i.server_key.clone(),
        DUMMY_SERVER_KEY,
        i,
    )?;
    let update_key = check_key(
        "DESKINVOLVE_UPDATE_KEY",
        i.update_key.clone(),
        DUMMY_UPDATE_KEY,
        i,
    )?;
    if server_key == update_key {
        return Err("the server key and the update key must differ".into());
    }
    Ok(Brand {
        flavour,
        server_key,
        update_key,
    })
}
