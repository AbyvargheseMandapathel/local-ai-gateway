use async_trait::async_trait;

use crate::providers::adapter_trait::{ChatCompletionRequest, ChatCompletionResponse};
use crate::skills::skill_trait::Skill;

pub struct JsonCleanerSkill;

#[async_trait]
impl Skill for JsonCleanerSkill {
    fn name(&self) -> &str {
        "json_cleaner"
    }

    async fn execute_response(
        &self,
        _request: &ChatCompletionRequest,
        response: ChatCompletionResponse,
    ) -> ChatCompletionResponse {
        response
    }
}
