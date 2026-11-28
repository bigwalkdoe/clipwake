#[tokio::test]
async fn mcp_module_exposes_run_stdio() {
    let socket = std::path::PathBuf::from("/tmp/does-not-exist-clipwake.sock");
    let err = clipwake::mcp::run_stdio(socket).await.unwrap_err().to_string();
    assert!(err.contains("cw daemon") || err.to_lowercase().contains("socket"));
}
