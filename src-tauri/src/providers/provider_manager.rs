
use std::sync::Arc;

use crate::providers::adapter_trait::ProviderAdapter;

#[derive(Default)]
pub struct ProviderManager {
    adapters: Vec<(String, Arc<dyn ProviderAdapter>)>,
}

impl ProviderManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register(&mut self, adapter: Arc<dyn ProviderAdapter>) {
        // If it already exists, replace it, keeping order. Otherwise push.
        let id = adapter.id().to_string();
        if let Some(pos) = self.adapters.iter().position(|(k, _)| k == &id) {
            self.adapters[pos] = (id, adapter);
        } else {
            self.adapters.push((id, adapter));
        }
    }

    pub fn get(&self, provider_id: &str) -> Option<Arc<dyn ProviderAdapter>> {
        self.adapters
            .iter()
            .find(|(k, _)| k == provider_id)
            .map(|(_, v)| v.clone())
    }

    pub fn list(&self) -> Vec<Arc<dyn ProviderAdapter>> {
        self.adapters.iter().map(|(_, v)| v.clone()).collect()
    }
}
