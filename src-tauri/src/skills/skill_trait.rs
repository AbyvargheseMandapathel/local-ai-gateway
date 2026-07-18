use async_trait::async_trait;

use crate::providers::adapter_trait::{ChatCompletionRequest, ChatCompletionResponse};

pub enum RequestOutcome {
    Continue(ChatCompletionRequest),
    ShortCircuit(ChatCompletionResponse),
}

#[async_trait]
pub trait Skill: Send + Sync {
    fn name(&self) -> &str;
    fn supports_streaming(&self) -> bool {
        false
    }

    async fn execute_request(&self, request: ChatCompletionRequest) -> RequestOutcome {
        RequestOutcome::Continue(request)
    }

    async fn execute_response(
        &self,
        _request: &ChatCompletionRequest,
        response: ChatCompletionResponse,
    ) -> ChatCompletionResponse {
        response
    }
}
