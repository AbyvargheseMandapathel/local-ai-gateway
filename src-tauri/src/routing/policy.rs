use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingPolicy {
    pub id: String,
    pub name: String,
    pub rules: Vec<RoutingRule>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingRule {
    pub condition: Condition,
    pub action: Action,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Condition {
    ModelEquals { model: String },
    TokensGreaterThan { count: u32 },
    ProjectEquals { project: String },
    ProviderHealthy { provider_id: String },
    LatencyLessThan { millis: u32 },
    BudgetRemainingGreaterThan { cents: u32 },
    Always,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Action {
    RouteTo { provider_id: String },
    Fallback { provider_id: String },
    Split { weighted_providers: Vec<(String, f32)> },
    CacheOnly,
    ManualOverride,
}
