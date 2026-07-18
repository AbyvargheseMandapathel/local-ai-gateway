use std::sync::Arc;

use crate::providers::adapter_trait::{ChatCompletionRequest, ChatCompletionResponse};
use crate::skills::skill_trait::{RequestOutcome, Skill};

pub struct SkillsPipeline {
    skills: Vec<Arc<dyn Skill>>,
}

impl SkillsPipeline {
    pub fn new(skills: Vec<Arc<dyn Skill>>) -> Self {
        Self { skills }
    }

    pub async fn run_request(
        &self,
        mut request: ChatCompletionRequest,
    ) -> RequestOutcome {
        for skill in &self.skills {
            match skill.execute_request(request).await {
                RequestOutcome::Continue(next) => request = next,
                short_circuit @ RequestOutcome::ShortCircuit(_) => return short_circuit,
            }
        }
        RequestOutcome::Continue(request)
    }

    pub async fn run_response(
        &self,
        request: &ChatCompletionRequest,
        mut response: ChatCompletionResponse,
    ) -> ChatCompletionResponse {
        for skill in &self.skills {
            response = skill.execute_response(request, response).await;
        }
        response
    }
}
