use async_trait::async_trait;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::hash::{DefaultHasher, Hash, Hasher};

use crate::providers::adapter_trait::{ChatCompletionRequest, ChatCompletionResponse};
use crate::skills::skill_trait::{RequestOutcome, Skill};

#[derive(Default)]
pub struct CacheLookupSkill {
    cache: Arc<Mutex<HashMap<u64, ChatCompletionResponse>>>,
}

impl CacheLookupSkill {
    fn hash_request(req: &ChatCompletionRequest) -> u64 {
        let mut hasher = DefaultHasher::new();
        req.model.hash(&mut hasher);
        for msg in &req.messages {
            msg.role.hash(&mut hasher);
            msg.content.as_text().unwrap_or("").hash(&mut hasher);
        }
        hasher.finish()
    }
}

#[async_trait]
impl Skill for CacheLookupSkill {
    fn name(&self) -> &str {
        "cache_lookup"
    }

    async fn execute_request(&self, request: ChatCompletionRequest) -> RequestOutcome {
        let hash = Self::hash_request(&request);
        let cached_res = {
            let map = self.cache.lock().unwrap();
            map.get(&hash).cloned()
        };

        if let Some(mut res) = cached_res {
            res.id = format!("cached-{}", res.id); // Tag as cached
            return RequestOutcome::ShortCircuit(res);
        }

        RequestOutcome::Continue(request)
    }

    async fn execute_response(
        &self,
        request: &ChatCompletionRequest,
        response: ChatCompletionResponse,
    ) -> ChatCompletionResponse {
        let hash = Self::hash_request(request);
        {
            let mut map = self.cache.lock().unwrap();
            map.insert(hash, response.clone());
        }
        response
    }
}
