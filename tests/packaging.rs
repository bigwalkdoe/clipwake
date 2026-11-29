use std::path::PathBuf;

fn repo_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

#[test]
fn packaging_metadata_present() {
    let cargo = std::fs::read_to_string(repo_root().join("Cargo.toml")).unwrap();
    assert!(cargo.contains("[profile.release]"));
    assert!(cargo.contains("strip = true"));

    let releasing = repo_root().join("docs/releasing.md");
    assert!(releasing.exists(), "docs/releasing.md should exist");
}
