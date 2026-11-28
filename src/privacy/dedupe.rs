use sha2::{Digest, Sha256};

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

#[derive(Debug, Default)]
pub struct ContentDeduper {
    last_hash: Option<String>,
}

impl ContentDeduper {
    pub fn new() -> Self {
        Self { last_hash: None }
    }

    pub fn should_store(&mut self, content: &str) -> bool {
        let hash = sha256_hex(content.as_bytes());
        if self.last_hash.as_deref() == Some(hash.as_str()) {
            return false;
        }
        self.last_hash = Some(hash);
        true
    }
}

pub fn exceeds_max_item_bytes(content: &str, max_item_bytes: usize) -> bool {
    content.len() > max_item_bytes
}
