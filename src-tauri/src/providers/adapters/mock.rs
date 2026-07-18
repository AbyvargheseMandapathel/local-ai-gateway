use async_trait::async_trait;
use uuid::Uuid;

use crate::providers::adapter_trait::{
    AdapterError, ChatChoice, ChatCompletionRequest, ChatCompletionResponse, ChatMessage,
    EmbeddingsRequest, EmbeddingsResponse, ModelInfo, ProviderAdapter, Usage,
};

pub struct MockAdapter {
    id: String,
    name: String,
}

impl MockAdapter {
    pub fn new() -> Self {
        Self {
            id: "mock".to_string(),
            name: "Mock Provider".to_string(),
        }
    }
}

#[async_trait]
impl ProviderAdapter for MockAdapter {
    fn id(&self) -> &str {
        &self.id
    }

    fn name(&self) -> &str {
        &self.name
    }

    async fn health_check(&self) -> Result<bool, AdapterError> {
        Ok(true)
    }

    async fn models(&self) -> Result<Vec<ModelInfo>, AdapterError> {
        Ok(vec![ModelInfo {
            provider_id: self.id.clone(),
            model_id: "mock-gpt".to_string(),
            capabilities: vec!["chat".to_string(), "embeddings".to_string()],
        }])
    }

    fn supports_streaming(&self, _model: &str) -> bool {
        false
    }

    async fn chat_completion(
        &self,
        request: ChatCompletionRequest,
    ) -> Result<ChatCompletionResponse, AdapterError> {
        let last_user_msg = request
            .messages
            .last()
            .and_then(|m| m.content.as_text().map(|s| s.to_string()))
            .unwrap_or_default();

        let prompt_tokens = last_user_msg.split_whitespace().count() as u32;
        let reply = format!("Mock response to: {}", last_user_msg);
        let completion_tokens = reply.split_whitespace().count() as u32;

        Ok(ChatCompletionResponse {
            id: Uuid::new_v4().to_string(),
            model: request.model,
            choices: vec![ChatChoice {
                index: 0,
                message: ChatMessage {
                    role: "assistant".to_string(),
                    content: crate::providers::adapter_trait::ChatContent::Text(reply),
                },
                finish_reason: "stop".to_string(),
            }],
            usage: Usage {
                prompt_tokens,
                completion_tokens,
                total_tokens: prompt_tokens + completion_tokens,
            },
        })
    }

    async fn embeddings(
        &self,
        request: EmbeddingsRequest,
    ) -> Result<EmbeddingsResponse, AdapterError> {
        let embeddings = request
            .input
            .iter()
            .map(|_| vec![0.0f32; 8])
            .collect::<Vec<_>>();
        let total = request.input.len() as u32;

        Ok(EmbeddingsResponse {
            model: request.model,
            embeddings,
            usage: Usage {
                prompt_tokens: total,
                completion_tokens: 0,
                total_tokens: total,
            },
        })
    }

    fn estimate_cost(&self, _prompt_tokens: u32, _completion_tokens: u32) -> u32 {
        0
    }
}
