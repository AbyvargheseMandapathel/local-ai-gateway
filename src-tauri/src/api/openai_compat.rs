use axum::{extract::State, http::StatusCode, response::IntoResponse, Json};
use serde_json::json;
use std::sync::Arc;
use std::time::Instant;

use crate::db::repo::{self, RequestRow};
use crate::providers::adapter_trait::ChatCompletionRequest;
use crate::AppState;

pub async fn list_models(State(state): State<Arc<AppState>>) -> impl IntoResponse {
    let adapters = {
        let manager = state.provider_manager.lock().unwrap();
        manager.list()
    };

    let mut all_models = Vec::new();
    for adapter in adapters {
        if let Ok(models) = adapter.models().await {
            all_models.extend(models);
        }
    }
    Json(json!({ "object": "list", "data": all_models }))
}

fn estimate_tokens(req: &ChatCompletionRequest) -> usize {
    let bpe = tiktoken_rs::cl100k_base().unwrap();
    let mut tokens = 0;
    for msg in &req.messages {
        tokens += bpe.encode_with_special_tokens(msg.content.as_text().unwrap_or("")).len();
    }
    tokens
}

pub async fn chat_completions(
    State(state): State<Arc<AppState>>,
    Json(original_payload): Json<ChatCompletionRequest>,
) -> impl IntoResponse {
    let started = Instant::now();

    // 1. Calculate original tokens using tiktoken-rs
    let original_tokens = estimate_tokens(&original_payload) as i64;

    let outcome = state.skills_pipeline.run_request(original_payload.clone()).await;
    let payload = match outcome {
        crate::skills::skill_trait::RequestOutcome::Continue(req) => req,
        crate::skills::skill_trait::RequestOutcome::ShortCircuit(resp) => {
            // 2. Cache hit (ShortCircuit): record in DB
            let latency_ms = started.elapsed().as_millis() as i64;
            let tokens_processed = resp.usage.total_tokens as i64;
            
            {
                let conn = state.db.lock().unwrap();
                let _ = repo::insert_request(
                    &conn,
                    &RequestRow {
                        id: uuid::Uuid::new_v4().to_string(),
                        timestamp: chrono::Utc::now().to_rfc3339(),
                        provider_id: Some("cache".to_string()),
                        model: Some(original_payload.model.clone()),
                        tokens_original: original_tokens,
                        tokens_processed,
                        tokens_saved: tokens_processed, // 100% saved
                        cost_cents: 0,
                        latency_ms,
                        status: "success".to_string(),
                        cache_hit: true,
                        retry_count: 0,
                    },
                );
            }
            return Json(resp).into_response();
        }
    };

    let model = payload.model.clone();

    let adapters = {
        let manager = state.provider_manager.lock().unwrap();
        manager.list()
    };

    if adapters.is_empty() {
        return (
            StatusCode::SERVICE_UNAVAILABLE,
            Json(json!({ "error": "no provider available. Please configure one in the UI." })),
        )
            .into_response();
    }

    let mut errors = Vec::new();
    let mut provider_id = String::new();
    let mut result = Err(crate::providers::adapter_trait::AdapterError::RequestFailed("Unknown".to_string()));
    let mut successful_adapter = None;

    for adapter in adapters {
        provider_id = adapter.id().to_string();
        match adapter.chat_completion(payload.clone()).await {
            Ok(res) => {
                result = Ok(res);
                successful_adapter = Some(adapter);
                break;
            }
            Err(e) => {
                errors.push(format!("Provider {} failed: {}", adapter.name(), e));
                result = Err(crate::providers::adapter_trait::AdapterError::RequestFailed(errors.join(" | ")));
            }
        }
    }
    let latency_ms = started.elapsed().as_millis() as i64;

    let row_id = uuid::Uuid::new_v4().to_string();
    let (status, tokens_sent_to_provider, tokens_processed, cost_cents) = match &result {
        Ok(resp) => (
            "success".to_string(),
            resp.usage.prompt_tokens as i64,
            resp.usage.total_tokens as i64,
            successful_adapter.unwrap().estimate_cost(resp.usage.prompt_tokens, resp.usage.completion_tokens) as i64,
        ),
        Err(_) => ("error".to_string(), 0, 0, 0),
    };

    // 3. Calculate tokens saved by skills compression
    let tokens_saved = if status == "success" {
        std::cmp::max(0, original_tokens - tokens_sent_to_provider)
    } else {
        0
    };

    {
        let conn = state.db.lock().unwrap();
        let _ = repo::insert_request(
            &conn,
            &RequestRow {
                id: row_id,
                timestamp: chrono::Utc::now().to_rfc3339(),
                provider_id: Some(provider_id),
                model: Some(model),
                tokens_original: original_tokens,
                tokens_processed,
                tokens_saved,
                cost_cents,
                latency_ms,
                status,
                cache_hit: false,
                retry_count: errors.len() as i64,
            },
        );
    }

    match result {
        Ok(resp) => {
            let processed_resp = state.skills_pipeline.run_response(&payload, resp).await;
            Json(processed_resp).into_response()
        },
        Err(e) => (
            StatusCode::BAD_GATEWAY,
            Json(json!({ "error": e.to_string() })),
        )
            .into_response(),
    }
}

pub async fn health() -> impl IntoResponse {
    Json(json!({ "status": "ok" }))
}
