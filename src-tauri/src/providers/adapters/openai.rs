use async_trait::async_trait;
use reqwest::Client;
use serde_json::json;

use crate::providers::adapter_trait::{
    AdapterError, ChatCompletionRequest, ChatCompletionResponse, EmbeddingsRequest,
    EmbeddingsResponse, ModelInfo, ProviderAdapter,
};

pub struct OpenAiAdapter {
    id: String,
    name: String,
    api_key: String,
    base_url: String,
    client: Client,
}

impl OpenAiAdapter {
    pub fn new(id: impl Into<String>, api_key: impl Into<String>, base_url: Option<String>) -> Self {
        let mut url = base_url.unwrap_or_else(|| "https://api.openai.com/v1".to_string());
        if url.trim().is_empty() {
            url = "https://api.openai.com/v1".to_string();
        }
        Self {
            id: id.into(),
            name: "OpenAI".to_string(),
            api_key: api_key.into(),
            base_url: url,
            client: Client::new(),
        }
    }
}

#[async_trait]
impl ProviderAdapter for OpenAiAdapter {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        &self.name
    }

    async fn health_check(&self) -> Result<bool, AdapterError> {
        let resp = self
            .client
            .get(format!("{}/models", self.base_url))
            .bearer_auth(&self.api_key)
            .send()
            .await
            .map_err(|e| AdapterError::RequestFailed(e.to_string()))?;
        Ok(resp.status().is_success())
    }

    async fn models(&self) -> Result<Vec<ModelInfo>, AdapterError> {
        let resp = self
            .client
            .get(format!("{}/models", self.base_url))
            .bearer_auth(&self.api_key)
            .send()
            .await
            .map_err(|e| AdapterError::RequestFailed(e.to_string()))?;

        if !resp.status().is_success() {
            return Ok(vec![]);
        }

        let body: serde_json::Value = resp
            .json()
            .await
            .map_err(|e| AdapterError::RequestFailed(e.to_string()))?;

        let mut models = Vec::new();
        if let Some(data) = body["data"].as_array() {
            for item in data {
                if let Some(model_id) = item["id"].as_str() {
                    models.push(ModelInfo {
                        provider_id: self.id.clone(),
                        model_id: model_id.to_string(),
                        capabilities: vec!["chat".to_string()],
                    });
                }
            }
        }
        
        Ok(models)
    }

    fn supports_streaming(&self, _model: &str) -> bool {
        true
    }

    async fn chat_completion(
        &self,
        request: ChatCompletionRequest,
    ) -> Result<ChatCompletionResponse, AdapterError> {
        let body = json!({
            "model": request.model,
            "messages": request.messages,
            "stream": false,
        });

        let resp = self
            .client
            .post(format!("{}/chat/completions", self.base_url))
            .bearer_auth(&self.api_key)
            .json(&body)
            .send()
            .await
            .map_err(|e| AdapterError::RequestFailed(e.to_string()))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let error_text = resp.text().await.unwrap_or_default();
            return Err(AdapterError::RequestFailed(format!("Provider error ({}): {}", status, error_text)));
        }

        resp.json::<ChatCompletionResponse>()
            .await
            .map_err(|e| AdapterError::RequestFailed(e.to_string()))
    }

    async fn embeddings(
        &self,
        _request: EmbeddingsRequest,
    ) -> Result<EmbeddingsResponse, AdapterError> {
        Err(AdapterError::Unsupported(
            "embeddings not yet implemented for OpenAI adapter".to_string(),
        ))
    }

    fn estimate_cost(&self, prompt_tokens: u32, completion_tokens: u32) -> u32 {
        // Rough placeholder cent estimate; replace with real per-model pricing table.
        ((prompt_tokens + completion_tokens) as f32 * 0.001) as u32
    }
}
