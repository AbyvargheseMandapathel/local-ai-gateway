use crate::analytics::models::UsageSummary;

pub fn empty_summary() -> UsageSummary {
    UsageSummary {
        total_requests: 0,
        tokens_original: 0,
        tokens_processed: 0,
        tokens_saved: 0,
        cost_cents: 0,
        cache_hit_ratio: 0.0,
    }
}
