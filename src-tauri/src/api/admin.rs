use axum::{extract::{Path, State}, http::StatusCode, response::IntoResponse, Json};
use serde::Deserialize;
use serde_json::json;
use std::sync::Arc;

use crate::db::repo::{self, NewProvider, NewRoutingPolicy};
use crate::AppState;

fn db_err(e: rusqlite::Error) -> (StatusCode, Json<serde_json::Value>) {
    (
        StatusCode::INTERNAL_SERVER_ERROR,
        Json(json!({ "error": e.to_string() })),
    )
}

// ----- Providers -----

pub async fn list_providers(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let conn = state.db.lock().unwrap();
    match repo::list_providers(&conn) {
        Ok(providers) => Json(providers).into_response(),
        Err(e) => db_err(e).into_response(),
    }
}

pub async fn create_provider(
    State(state): State<Arc<AppState>>,
    Json(input): Json<NewProvider>,
) -> impl IntoResponse {
    let conn = state.db.lock().unwrap();
    match repo::create_provider(&conn, input) {
        Ok(provider) => (StatusCode::CREATED, Json(provider)).into_response(),
        Err(e) => db_err(e).into_response(),
    }
}

#[derive(serde::Deserialize)]
pub struct ToggleBody {
    pub enabled: bool,
}

pub async fn set_provider_enabled(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(body): Json<ToggleBody>,
) -> impl IntoResponse {
    let conn = state.db.lock().unwrap();
    match repo::set_provider_enabled(&conn, &id, body.enabled) {
        Ok(_) => Json(json!({ "ok": true })).into_response(),
        Err(e) => db_err(e).into_response(),
    }
}

pub async fn delete_provider(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let conn = state.db.lock().unwrap();
    match repo::delete_provider(&conn, &id) {
        Ok(_) => Json(json!({ "ok": true })).into_response(),
        Err(e) => db_err(e).into_response(),
    }
}

// ----- Routing policies -----

pub async fn list_routing_policies(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let conn = state.db.lock().unwrap();
    match repo::list_routing_policies(&conn) {
        Ok(policies) => Json(policies).into_response(),
        Err(e) => db_err(e).into_response(),
    }
}

pub async fn create_routing_policy(
    State(state): State<Arc<AppState>>,
    Json(input): Json<NewRoutingPolicy>,
) -> impl IntoResponse {
    let conn = state.db.lock().unwrap();
    match repo::create_routing_policy(&conn, input) {
        Ok(policy) => (StatusCode::CREATED, Json(policy)).into_response(),
        Err(e) => db_err(e).into_response(),
    }
}

pub async fn delete_routing_policy(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
) -> impl IntoResponse {
    let conn = state.db.lock().unwrap();
    match repo::delete_routing_policy(&conn, &id) {
        Ok(_) => Json(json!({ "ok": true })).into_response(),
        Err(e) => db_err(e).into_response(),
    }
}

// ----- Skills -----

pub async fn list_skills(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let conn = state.db.lock().unwrap();
    match repo::list_skills(&conn) {
        Ok(skills) => Json(skills).into_response(),
        Err(e) => db_err(e).into_response(),
    }
}

pub async fn set_skill_enabled(
    State(state): State<Arc<AppState>>,
    Path(id): Path<String>,
    Json(body): Json<ToggleBody>,
) -> impl IntoResponse {
    let conn = state.db.lock().unwrap();
    match repo::set_skill_enabled(&conn, &id, body.enabled) {
        Ok(_) => Json(json!({ "ok": true })).into_response(),
        Err(e) => db_err(e).into_response(),
    }
}

#[derive(Deserialize)]
pub struct UpdateSkillPositionsBody {
    pub ordered_ids: Vec<String>,
}

pub async fn update_skill_positions(
    State(state): State<Arc<AppState>>,
    Json(body): Json<UpdateSkillPositionsBody>,
) -> impl IntoResponse {
    let mut conn = state.db.lock().unwrap();
    match repo::update_skill_positions(&mut conn, body.ordered_ids) {
        Ok(_) => Json(json!({ "ok": true })).into_response(),
        Err(e) => db_err(e).into_response(),
    }
}
#[derive(Deserialize)]
pub struct CreateSkillBody {
    pub name: String,
}

pub async fn create_skill(
    State(state): State<Arc<AppState>>,
    Json(body): Json<CreateSkillBody>,
) -> impl IntoResponse {
    let conn = state.db.lock().unwrap();
    match repo::create_skill(&conn, &body.name) {
        Ok(skill) => Json(skill).into_response(),
        Err(e) => db_err(e).into_response(),
    }
}

// ----- Requests -----

pub async fn list_requests(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let conn = state.db.lock().unwrap();
    match repo::list_requests(&conn, 200) {
        Ok(requests) => Json(requests).into_response(),
        Err(e) => db_err(e).into_response(),
    }
}

// ----- Analytics -----

pub async fn usage_summary(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let conn = state.db.lock().unwrap();
    match repo::usage_summary(&conn) {
        Ok(summary) => Json(summary).into_response(),
        Err(e) => db_err(e).into_response(),
    }
}

pub async fn daily_usage(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let conn = state.db.lock().unwrap();
    match repo::get_daily_usage(&conn) {
        Ok(usage) => Json(usage).into_response(),
        Err(e) => db_err(e).into_response(),
    }
}

pub async fn fallback_history(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let conn = state.db.lock().unwrap();
    match repo::get_fallback_history(&conn) {
        Ok(history) => Json(history).into_response(),
        Err(e) => db_err(e).into_response(),
    }
}

// ----- System -----

pub async fn system_info() -> impl IntoResponse {
    let username = std::env::var("USER").or_else(|_| std::env::var("USERNAME")).unwrap_or_else(|_| "admin".to_string());
    let hostname = std::env::var("HOSTNAME").or_else(|_| std::env::var("COMPUTERNAME")).unwrap_or_else(|_| "localhost".to_string());
    Json(json!({
        "username": username,
        "hostname": hostname
    })).into_response()
}

// ----- Cache -----

pub async fn list_cache(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let conn = state.db.lock().unwrap();
    match repo::list_cache_entries(&conn) {
        Ok(entries) => Json(entries).into_response(),
        Err(e) => db_err(e).into_response(),
    }
}

pub async fn purge_cache(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let conn = state.db.lock().unwrap();
    match repo::purge_cache(&conn) {
        Ok(count) => Json(json!({ "purged": count })).into_response(),
        Err(e) => db_err(e).into_response(),
    }
}
