//! **RFC-0026 criterion 10, at process level: the local zone after
//! `env.unset`.**
//!
//! The process's `TZ` is never set in a test: the workspace is edition 2024,
//! where `std::env::set_var` is `unsafe` and races with parallel tests. So a
//! child `bund2` runs with `TZ=Asia/Tokyo` in its environment. It rests on
//! RFC-0025 §S2: a VM whose environment is `Inherited` reads the process's,
//! and `env.unset` copies it once into `Owned` and edits the copy.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::process::Command;

/// What §S6's lookup gives with no `TZ`: the zone `/etc/localtime` links to
/// below a `zoneinfo` directory, else its refusal, computed here.
fn expected_without_tz() -> String {
    let path = std::path::Path::new("/etc/localtime");
    if std::fs::read(path).is_err() {
        return "TZ.LOCAL returns: no local time zone: TZ is not set and /etc/localtime \
                cannot be read"
            .to_string();
    }
    std::fs::read_link(path)
        .ok()
        .and_then(|t| {
            let t = t.to_str()?.to_string();
            let i = t.rfind("zoneinfo/")?;
            let name = t[i + "zoneinfo/".len()..].to_string();
            (!name.is_empty()).then_some(name)
        })
        .unwrap_or_else(|| "TZ.LOCAL returns: the local time zone has no name".to_string())
}

#[test]
fn tz_local_reads_the_vm_s_tz_and_after_unset_etc_localtime() {
    let dir = std::env::temp_dir().join(format!("bund2-tz-cli-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let first = dir.join("first.bund");
    std::fs::write(&first, "tz.local println").unwrap();
    let second = dir.join("second.bund");
    std::fs::write(&second, "\"TZ\" env.unset tz.local println").unwrap();
    let run = |file: &std::path::Path| {
        let out = Command::new(env!("CARGO_BIN_EXE_bund2"))
            .env("TZ", "Asia/Tokyo")
            .env(
                "XDG_CONFIG_HOME",
                std::env::temp_dir().join(format!("bund2-test-config-{}", std::process::id())),
            )
            .env("COLUMNS", "1000")
            .arg("script")
            .arg("--file")
            .arg(file)
            .output()
            .unwrap();
        (
            String::from_utf8_lossy(&out.stdout).into_owned(),
            String::from_utf8_lossy(&out.stderr).into_owned(),
        )
    };
    let (out, err) = run(&first);
    assert_eq!(out.trim(), "Asia/Tokyo", "{err}");
    let want = expected_without_tz();
    let (out, err) = run(&second);
    if want.starts_with("TZ.LOCAL returns:") {
        assert!(err.contains(&want), "{out}{err}");
    } else {
        assert_eq!(out.trim(), want, "{err}");
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
