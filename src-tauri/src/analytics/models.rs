use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct UsageSummary {
    pub total_requests: u64,
    pub tokens_original: u64,
    pub tokens_processed: u64,
    pub tokens_saved: u64,
    pub cost_cents: u64,
    pub cache_hit_ratio: f32,
}
