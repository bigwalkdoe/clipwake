#[tokio::test]
async fn mcp_module_exposes_run_stdio() {
    let socket = std::path::PathBuf::from("/tmp/does-not-exist-clipwake.sock");
    let err = clipwake::mcp::run_stdio(socket).await.unwrap_err().to_string();
    assert!(err.contains("cw daemon") || err.to_lowercase().contains("socket"));
}

#[tokio::test]
async fn mcp_tools_map_to_ipc() {
    let rt = clipwake::testutil::start_test_daemon().await;
    clipwake::ipc::client::inject_test_clipboard(&rt.socket, "app", "win", "hello mcp")
        .await
        .unwrap();
    let result = clipwake::mcp::server::call_search_context(&rt.socket, "hello", "all", 60)
        .await
        .unwrap();
    assert!(result.to_string().contains("hello"));
}
