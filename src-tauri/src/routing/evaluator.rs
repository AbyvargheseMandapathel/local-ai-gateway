use crate::routing::policy::{Action, Condition, RoutingPolicy};

pub struct RequestContext {
    pub model: String,
    pub tokens: u32,
    pub project: Option<String>,
    pub budget_remaining_cents: u32,
}

pub fn evaluate(policy: &RoutingPolicy, ctx: &RequestContext) -> Option<Action> {
    for rule in &policy.rules {
        if condition_matches(&rule.condition, ctx) {
            return Some(rule.action.clone());
        }
    }
    None
}

fn condition_matches(condition: &Condition, ctx: &RequestContext) -> bool {
    match condition {
        Condition::Always => true,
        Condition::ModelEquals { model } => &ctx.model == model,
        Condition::TokensGreaterThan { count } => ctx.tokens > *count,
        Condition::ProjectEquals { project } => ctx.project.as_deref() == Some(project.as_str()),
        Condition::BudgetRemainingGreaterThan { cents } => ctx.budget_remaining_cents > *cents,
        // Provider health / latency checks require live provider state,
        // wired up once health-check worker feeds this evaluator.
        Condition::ProviderHealthy { .. } => true,
        Condition::LatencyLessThan { .. } => true,
    }
}
