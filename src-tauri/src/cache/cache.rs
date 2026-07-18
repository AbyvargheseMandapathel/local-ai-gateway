use std::collections::HashMap;
use std::sync::Mutex;

pub struct CacheEntry {
    pub response_json: String,
    pub tokens_saved: u32,
}

#[derive(Default)]
pub struct Cache {
    entries: Mutex<HashMap<String, CacheEntry>>,
}

impl Cache {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get(&self, key: &str) -> Option<String> {
        self.entries
            .lock()
            .unwrap()
            .get(key)
            .map(|e| e.response_json.clone())
    }

    pub fn put(&self, key: String, entry: CacheEntry) {
        self.entries.lock().unwrap().insert(key, entry);
    }
}
