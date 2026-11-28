#[tokio::test]
async fn status_reports_store_capabilities_and_current_context() {
    let rt = clipwake::testutil::start_test_daemon().await;
    let resp = clipwake::ipc::client::status(&rt.socket).await.unwrap();
    assert!(resp.store.clipboard_count >= 0);
    assert!(!resp.capabilities.backend.is_empty());
    // response includes memory usage, current focused window, latest clipboard summary (Option A metadata for images)
    let _ = resp.store.memory_bytes;
    let _ = resp.current_window;
    let _ = resp.latest_clipboard;
}

#[tokio::test]
async fn missing_daemon_returns_actionable_error() {
    let err = clipwake::ipc::client::status(std::path::Path::new("/tmp/nope.sock"))
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("cw daemon"));
}
