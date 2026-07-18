use async_trait::async_trait;
use reqwest::Client;
use serde_json::{json, Value};

use crate::providers::adapter_trait::{
    AdapterError, ChatChoice, ChatCompletionRequest, ChatCompletionResponse, ChatMessage,
    EmbeddingsRequest, EmbeddingsResponse, ModelInfo, ProviderAdapter, Usage,
};

pub struct AnthropicAdapter {
    id: String,
    api_key: String,
    base_url: String,
    client: Client,
}

impl AnthropicAdapter {
    pub fn new(id: String, api_key: String, base_url: Option<String>) -> Self {
        Self {
            id,
            api_key,
            base_url: base_url.unwrap_or_else(|| "https://api.anthropic.com/v1".to_string()),
            client: Client::new(),
        }
    }
}

#[async_trait]
impl ProviderAdapter for AnthropicAdapter {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        "Anthropic API"
    }

    async fn health_check(&self) -> Result<bool, AdapterError> {
        Ok(true) // Anthropic doesn't have a simple health endpoint without auth
    }

    async fn models(&self) -> Result<Vec<ModelInfo>, AdapterError> {
        Ok(vec![])
    }

    fn supports_streaming(&self, _model: &str) -> bool {
        true
    }

    async fn chat_completion(
        &self,
        request: ChatCompletionRequest,
    ) -> Result<ChatCompletionResponse, AdapterError> {
        // Translate OpenAI request to Anthropic request
        let mut system_text = String::new();
        let mut anthropic_messages = Vec::new();

        for msg in request.messages {
            if msg.role == "system" {
                if !system_text.is_empty() {
                    system_text.push_str("\n\n");
                }
                system_text.push_str(msg.content.as_text().unwrap_or(""));
            } else {
                anthropic_messages.push(json!({
                    "role": msg.role,
                    "content": msg.content
                }));
            }
        }

        let mut body = json!({
            "model": request.model,
            "max_tokens": 4096, // Anthropic requires max_tokens
            "messages": anthropic_messages,
        });

        if !system_text.is_empty() {
            body.as_object_mut().unwrap().insert("system".to_string(), json!(system_text));
        }

        let resp = self
            .client
            .post(format!("{}/messages", self.base_url))
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .json(&body)
            .send()
            .await
            .map_err(|e| AdapterError::RequestFailed(e.to_string()))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let error_text = resp.text().await.unwrap_or_default();
            return Err(AdapterError::RequestFailed(format!(
                "Anthropic error ({}): {}",
                status, error_text
            )));
        }

        let anthropic_res: Value = resp
            .json()
            .await
            .map_err(|e| AdapterError::RequestFailed(e.to_string()))?;

        // Translate Anthropic response back to OpenAI response
        let text_content = anthropic_res["content"]
            .as_array()
            .and_then(|arr| arr.first())
            .and_then(|first| first["text"].as_str())
            .unwrap_or_default()
            .to_string();

        let input_tokens = anthropic_res["usage"]["input_tokens"].as_u64().unwrap_or(0) as u32;
        let output_tokens = anthropic_res["usage"]["output_tokens"].as_u64().unwrap_or(0) as u32;

        Ok(ChatCompletionResponse {
            id: anthropic_res["id"].as_str().unwrap_or("").to_string(),
            model: anthropic_res["model"].as_str().unwrap_or(&request.model).to_string(),
            choices: vec![ChatChoice {
                index: 0,
                message: ChatMessage {
                    role: "assistant".to_string(),
                    content: crate::providers::adapter_trait::ChatContent::Text(text_content),
                },
                finish_reason: anthropic_res["stop_reason"].as_str().unwrap_or("stop").to_string(),
            }],
            usage: Usage {
                prompt_tokens: input_tokens,
                completion_tokens: output_tokens,
                total_tokens: input_tokens + output_tokens,
            },
        })
    }

    async fn embeddings(
        &self,
        _request: EmbeddingsRequest,
    ) -> Result<EmbeddingsResponse, AdapterError> {
        Err(AdapterError::Unsupported(
            "Anthropic does not support embeddings yet".into(),
        ))
    }

    fn estimate_cost(&self, prompt_tokens: u32, completion_tokens: u32) -> u32 {
        // Rough estimate for sonnet
        let prompt_cost = (prompt_tokens as f64 / 1_000_000.0) * 300.0;
        let completion_cost = (completion_tokens as f64 / 1_000_000.0) * 1500.0;
        (prompt_cost + completion_cost) as u32
    }
}
