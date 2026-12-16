use std::path::PathBuf;
use std::process::Command;

fn fixture() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../tests/fixtures/ball.gif")
}

fn bin() -> Command {
    Command::new(env!("CARGO_BIN_EXE_gif2ascii"))
}

fn tmp(name: &str) -> PathBuf {
    std::env::temp_dir().join(format!("gif2ascii-test-{}-{name}", std::process::id()))
}

#[test]
fn exports_ansi_with_all_frames() {
    let out = tmp("all.ans");
    let st = bin()
        .arg(fixture())
        .args(["-w", "40", "-o"])
        .arg(&out)
        .status()
        .unwrap();
    assert!(st.success());
    let text = std::fs::read_to_string(&out).unwrap();
    assert_eq!(text.matches('\x0c').count(), 11, "12 frames -> 11 separators");
    assert!(text.contains("\x1b[38;2;"));
    let _ = std::fs::remove_file(out);
}

#[test]
fn single_frame_to_stdout_when_piped() {
    let o = bin()
        .arg(fixture())
        .args(["-w", "30", "--frame", "3", "--color", "mono"])
        .output()
        .unwrap();
    assert!(o.status.success());
    let s = String::from_utf8(o.stdout).unwrap();
    assert!(!s.contains('\x1b') && !s.contains('\x0c'));
    assert!(s.lines().count() >= 5);
}

#[test]
fn exports_transparent_gif() {
    let out = tmp("out.gif");
    let st = bin()
        .arg(fixture())
        .args(["-w", "30", "--bg", "transparent", "--scale", "2", "-o"])
        .arg(&out)
        .status()
        .unwrap();
    assert!(st.success());
    let bytes = std::fs::read(&out).unwrap();
    assert_eq!(&bytes[..6], b"GIF89a");
    let _ = std::fs::remove_file(out);
}

#[test]
fn reports_errors() {
    let o = bin().arg("does-not-exist.gif").output().unwrap();
    assert!(!o.status.success());
    assert!(String::from_utf8_lossy(&o.stderr).contains("does-not-exist.gif"));
    let o = bin().arg(fixture()).args(["--frame", "99"]).output().unwrap();
    assert!(!o.status.success());
    let o = bin().arg(fixture()).args(["-o", "x.unknown"]).output().unwrap();
    assert!(!o.status.success());
}

#[test]
fn completions() {
    let o = bin().args(["--completions", "bash"]).output().unwrap();
    assert!(o.status.success() && String::from_utf8_lossy(&o.stdout).contains("gif2ascii"));
}
