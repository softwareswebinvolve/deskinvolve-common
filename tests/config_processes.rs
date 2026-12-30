//! Several processes of the app share one settings file. None of them may lose the ID, the keys or
//! the permanent password while others write. Windows only: that is where replacing a file is not
//! atomic, and the check of the test folder fits only its paths.
#![cfg(windows)]
use hbb_common::{
    brand,
    config::{Config, APP_NAME},
};
use std::{
    process::{Command, Stdio},
    time::{Duration, Instant},
};

const ROLE: &str = "CONFIG_PROCESSES_ROLE";
const DIR: &str = "CONFIG_PROCESSES_DIR";

fn seconds() -> u64 {
    std::env::var("CONFIG_PROCESSES_SECONDS")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(5)
}

fn child(role: &str, dir: &str) -> Command {
    let mut c = Command::new(std::env::current_exe().unwrap());
    c.args(["--exact", "helper", "--nocapture"])
        .env(ROLE, role)
        .env(DIR, dir)
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    c
}

fn identity() -> String {
    format!(
        "identity {} {:?} {}",
        Config::get_id(),
        Config::get_key_pair().1,
        Config::has_permanent_password()
    )
}

/// Not a test of its own: what the started processes do.
#[test]
fn helper() {
    let Ok(role) = std::env::var(ROLE) else {
        return;
    };
    *APP_NAME.write().unwrap() = std::env::var(DIR).unwrap();
    if role == "write" {
        Config::get_id();
        let end = Instant::now() + Duration::from_secs(seconds());
        let mut on = false;
        while Instant::now() < end {
            on = !on;
            Config::set_key_confirmed(on);
        }
    } else {
        if role == "create" {
            Config::set_id("123456789");
            assert_eq!(
                Config::set_permanent_password("a-long-test-password-1"),
                brand::IS_SUPPORT
            );
        }
        let identity = identity();
        if role == "create" {
            // The keys are saved in the background; do not leave before that.
            std::thread::sleep(Duration::from_secs(1));
        }
        println!("\n{identity}");
    }
}

fn read(role: &str, dir: &str) -> String {
    let out = child(role, dir).output().unwrap();
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .find(|l| l.starts_with("identity "))
        .unwrap_or("no answer")
        .to_owned()
}

#[test]
fn processes_keep_id_keys_and_password() {
    let dir = format!("DeskInvolveTest{}", std::process::id());
    *APP_NAME.write().unwrap() = dir.clone();
    let folder = Config::file().parent().unwrap().parent().unwrap().to_owned();
    assert!(folder.ends_with(&dir) && !folder.exists(), "{folder:?}");

    let before = read("create", &dir);
    assert!(before.starts_with("identity 123456789 "), "{before}");
    assert_eq!(read("read", &dir), before, "wrong before any other process writes");

    let writers: Vec<_> = (0..3).map(|_| child("write", &dir).spawn().unwrap()).collect();
    let end = Instant::now() + Duration::from_secs(seconds());
    let readers: Vec<_> = (0..4)
        .map(|_| {
            let (dir, before) = (dir.clone(), before.clone());
            std::thread::spawn(move || {
                let (mut runs, mut wrong) = (0, 0);
                while Instant::now() < end {
                    runs += 1;
                    wrong += (read("read", &dir) != before) as u32;
                }
                (runs, wrong)
            })
        })
        .collect();
    let (mut runs, mut wrong) = (0, 0);
    for r in readers {
        let (a, b) = r.join().unwrap();
        runs += a;
        wrong += b;
    }
    for mut w in writers {
        assert!(w.wait().unwrap().success());
    }
    let after = read("read", &dir);
    let left: Vec<_> = std::fs::read_dir(Config::file().parent().unwrap())
        .unwrap()
        .map(|x| x.unwrap().path())
        .filter(|x| x.is_file() && x.extension() != Some("toml".as_ref()))
        .collect();
    std::fs::remove_dir_all(&folder).ok();
    println!("{runs} starts, {wrong} with another identity");
    assert_eq!(after, before, "the settings file has another identity now");
    assert_eq!(wrong, 0, "of {runs} starts");
    assert!(left.is_empty(), "copies of the settings stay behind: {:?}", left);
}
