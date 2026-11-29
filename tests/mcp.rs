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

#[tokio::test]
async fn mcp_resources_expose_context() {
    let rt = clipwake::testutil::start_test_daemon().await;
    clipwake::ipc::client::inject_test_clipboard(&rt.socket, "app", "win", "resource text")
        .await
        .unwrap();
    let now = clipwake::mcp::server::read_resource_text(&rt.socket, "clipwake://now")
        .await
        .unwrap();
    assert!(now.contains("clipboard_count") || now.contains("now"));
    let recent = clipwake::mcp::server::read_resource_text(&rt.socket, "clipwake://clipboard/recent")
        .await
        .unwrap();
    assert!(recent.contains("resource text"));
}
