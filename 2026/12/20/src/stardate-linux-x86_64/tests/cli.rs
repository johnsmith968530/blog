use std::{
    fs,
    os::unix::fs::MetadataExt,
    process::{Command, Output},
};
fn run(args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_stardate"))
        .args(args)
        .env_remove("TZ")
        .output()
        .unwrap()
}
fn ok(args: &[&str]) -> String {
    let o = run(args);
    assert!(
        o.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    String::from_utf8(o.stdout).unwrap()
}
fn bad(args: &[&str]) {
    let o = run(args);
    assert!(!o.status.success());
    assert!(!String::from_utf8_lossy(&o.stderr).contains("panicked"));
}
#[test]
fn calendar() {
    assert_eq!(ok(&["--date", "2024-07-02"]), "2024.500000000000000");
    assert_eq!(ok(&["--dts", "2026_5"]), "20260702_120000Z\n");
    assert_eq!(ok(&["--iso8601", "2026-5"]), "2026-07-02T12:00:00Z\n");
    assert_eq!(
        ok(&["--rfc2822", "2026.5"]),
        "Thu, 2 Jul 2026 12:00:00 +0000\n"
    );
    assert_eq!(
        ok(&["--iso8601", "--date", "2026-12-31 23:59:59.5Z"]),
        "2027-01-01T00:00:00Z\n"
    );
    assert_eq!(
        ok(&["--dts", "--epoch", "-0.000000001"]),
        "19691231_235959Z\n"
    );
}
#[test]
fn precision() {
    for s in [
        "-0.125",
        "0",
        "-1.000000001",
        "1767225600.123456789",
        "1798761599.999999999",
    ] {
        let sd = ok(&["--epoch", s, "--digits", "18"]);
        assert_eq!(ok(&["--to-epoch", &sd]), s);
    }
    assert_eq!(
        ok(&["--femtoyears", "2026.000000000000001"]),
        "2026000000000000001"
    );
    assert_eq!(ok(&["--digits", "0", "2026.7"]), "2027");
    assert_eq!(
        ok(&["--digits", "4", "--separator", ",", "2026.25"]),
        "2026,2500"
    );
    assert_eq!(
        ok(&["--short", "--hyphen", "2026.25", "--nl"]),
        "2026-250\n"
    );
    assert_eq!(ok(&["--medium", "--underscore", "2026.25"]), "2026_250000");
}
#[test]
fn zones() {
    assert_eq!(
        ok(&["--tz", "America/Los_Angeles", "--iso8601", "2026", "2026.5"]),
        "2025-12-31T16:00:00-08:00\n2026-07-02T05:00:00-07:00\n"
    );
    assert_eq!(
        ok(&[
            "--tz",
            "-07:00",
            "--date",
            "2026-06-10T12:00+0530",
            "--iso8601"
        ]),
        "2026-06-09T23:30:00-07:00\n"
    );
    assert_eq!(
        ok(&["--tz", "+0530", "--date", "2026-01-01 05:30", "--dts"]),
        "20260101_000000Z\n"
    );
    assert!(ok(&["--localtime", "--tz", "local", "2026"]).contains("in local "));
    for t in ["2026-03-08 02:30", "2026-11-01 01:30"] {
        bad(&["--date", t, "--tz", "America/Los_Angeles"])
    }
}
#[test]
fn intervals() {
    assert_eq!(ok(&["--diff", "2026.5", "2026"]), "6 months\n");
    assert_eq!(
        ok(&["--interval", "2026.5", "2026"]),
        "[2026.500000000000000 - 2026.000000000000000] (-6.000 months)\n"
    );
    assert_eq!(
        ok(&["--diff", "--signed", "--unit", "day", "2026.5", "2026"]),
        "-182.62125 days\n"
    );
    assert_eq!(
        ok(&["--diff", "--digits", "2", "1900", "2060"]),
        "2.00 lifespans\n"
    );
    assert_eq!(
        ok(&["--diff", "2026", "2026.000000000000001"]),
        "3.156e-08 seconds\n"
    );
    assert_eq!(
        ok(&[
            "--diff",
            "--unit",
            "fortnights",
            "--digits",
            "1",
            "2026",
            "2027"
        ]),
        "26.1 fortnights\n"
    );
}
#[test]
fn invalid() {
    for v in [
        &["--date", "2026-02-29"],
        &["--tz", "-24:01"],
        &["--diff", "2026"],
        &["--epoch", "NaN"],
        &["--iso8601", "bad"],
        &["--digits", "1001"],
    ] {
        bad(v)
    }
}
#[test]
fn files() {
    let dir = std::env::temp_dir().join(format!("stardate-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let p = dir.join("a.b.jpg");
    let path = p.to_str().unwrap();
    fs::write(&p, "original").unwrap();
    fs::File::open(&p)
        .unwrap()
        .set_modified(std::time::UNIX_EPOCH + std::time::Duration::new(1, 123456789))
        .unwrap();
    let m = p.metadata().unwrap();
    for (flag, secs, ns) in [
        ("--mtime", m.mtime(), m.mtime_nsec()),
        ("--ctime", m.ctime(), m.ctime_nsec()),
    ] {
        assert_eq!(
            ok(&[flag, path, "--to-epoch"]),
            format!("{secs}.{ns:09}")
                .trim_end_matches('0')
                .trim_end_matches('.')
        );
    }
    let preview = ok(&["--filename", path]);
    let target = preview.trim_end();
    assert!(target.ends_with(&format!("a.b-{}.jpg", ok(&["--mtime", path]))));
    assert!(ok(&["--filename", path, "--use-ctime"]).contains(&ok(&["--ctime", path])));
    fs::write(target, "existing").unwrap();
    bad(&["--rename", path]);
    assert_eq!(fs::read_to_string(target).unwrap(), "existing");
    fs::remove_file(target).unwrap();
    assert_eq!(ok(&["--rename", path]), preview);
    assert!(!p.exists());
    assert_eq!(fs::read_to_string(target).unwrap(), "original");
    fs::remove_dir_all(dir).unwrap();
}
