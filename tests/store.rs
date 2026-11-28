#[test]
fn store_round_trips_clipboard_and_searches() {
    let store = clipwake::store::sqlite::SqliteStore::open_memory().unwrap();
    let item = clipwake::model::ClipboardItem::new_text("com.mitchellh.ghostty", "zsh", "error[E0382]: borrow of moved value");
    let id = item.id.clone();
    store.insert_clipboard(&item).unwrap();
    let got = store.get_clipboard(&id).unwrap().unwrap();
    assert_eq!(got.content.as_deref(), Some("error[E0382]: borrow of moved value"));
    let hits = store.search("E0382", clipwake::model::SourceType::All, 120).unwrap();
    assert_eq!(hits.len(), 1);
}
