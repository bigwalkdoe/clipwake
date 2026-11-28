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
