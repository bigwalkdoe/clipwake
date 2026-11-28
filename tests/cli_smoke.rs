#[test]
fn cli_help_lists_core_commands() {
    let out = std::process::Command::new(assert_cmd::cargo::cargo_bin!("cw"))
        .arg("--help")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(out.status.success());
    for cmd in ["daemon", "mcp", "status", "pad", "clear"] {
        assert!(stdout.contains(cmd), "missing {cmd}");
    }
}

#[test]
fn pad_push_writes_markdown_file() {
    let dir = tempfile::tempdir().unwrap();
    let mut cmd = assert_cmd::Command::cargo_bin("cw").unwrap();
    cmd.env("CLIPWAKE_SCRATCHPAD_DIR", dir.path())
        .args(["pad", "push", "build-log"])
        .write_stdin("cargo test failed")
        .assert()
        .success();
    let body = std::fs::read_to_string(dir.path().join("build-log.md")).unwrap();
    assert_eq!(body, "cargo test failed");
}
