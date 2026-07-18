use async_trait::async_trait;

use crate::providers::adapter_trait::{ChatCompletionRequest, ChatCompletionResponse};
use crate::skills::skill_trait::Skill;

pub struct ConversationSummarizerSkill;

#[async_trait]
impl Skill for ConversationSummarizerSkill {
    fn name(&self) -> &str {
        "conversation_summarizer"
    }

    async fn execute_response(
        &self,
        _request: &ChatCompletionRequest,
        response: ChatCompletionResponse,
    ) -> ChatCompletionResponse {
        response
    }
}
