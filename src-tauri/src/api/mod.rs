pub mod admin;
pub mod openai_compat;
pub mod streaming;

use axum::{
    routing::{delete, get, post, put},
    Router,
};
use std::sync::Arc;
use tower_http::cors::CorsLayer;

use crate::AppState;

pub fn router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/health", get(openai_compat::health))
        .route("/v1/models", get(openai_compat::list_models))
        .route("/v1/chat/completions", post(openai_compat::chat_completions))
        .route(
            "/v1/admin/providers",
            get(admin::list_providers).post(admin::create_provider),
        )
        .route("/v1/admin/providers/:id", delete(admin::delete_provider))
        .route("/v1/admin/providers/:id/enabled", put(admin::set_provider_enabled))
        .route(
            "/v1/admin/routing-policies",
            get(admin::list_routing_policies).post(admin::create_routing_policy),
        )
        .route(
            "/v1/admin/routing-policies/:id",
            delete(admin::delete_routing_policy),
        )
        .route(
            "/v1/admin/skills",
            get(admin::list_skills).post(admin::create_skill),
        )
        .route("/v1/admin/skills/positions", put(admin::update_skill_positions))
        .route("/v1/admin/skills/:id/enabled", put(admin::set_skill_enabled))
        .route("/v1/admin/requests", get(admin::list_requests))
        .route("/v1/admin/analytics/summary", get(admin::usage_summary))
        .route("/v1/admin/analytics/daily", get(admin::daily_usage))
        .route("/v1/admin/analytics/fallbacks", get(admin::fallback_history))
        .route("/v1/admin/system", get(admin::system_info))
        .route("/v1/admin/cache", get(admin::list_cache))
        .route("/v1/admin/cache/purge", post(admin::purge_cache))
        .layer(CorsLayer::permissive())
        .with_state(state)
}
