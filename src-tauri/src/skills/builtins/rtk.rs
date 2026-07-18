use async_trait::async_trait;
use regex::Regex;

use crate::providers::adapter_trait::ChatCompletionRequest;
use crate::skills::skill_trait::{RequestOutcome, Skill};

#[derive(Default)]
pub struct RtkCompressorSkill {}

impl RtkCompressorSkill {
    pub fn new() -> Self {
        Self {}
    }

    fn compress_text(text: &str) -> String {
        let lines: Vec<&str> = text.lines().collect();
        if lines.len() < 10 {
            return text.to_string(); // Don't compress very short text
        }

        let mut compressed: Vec<String> = Vec::new();
        let mut i = 0;
        
        let whitespace_regex = Regex::new(r"^\s*$").unwrap();
        
        while i < lines.len() {
            let line = lines[i];
            
            // 1. Smart Filtering: Strip multiple blank lines
            if whitespace_regex.is_match(line) {
                if let Some(last) = compressed.last() {
                    if whitespace_regex.is_match(last) {
                        i += 1;
                        continue;
                    }
                }
            }

            // 2. Deduplication: Collapse repeated lines
            let mut repeat_count = 1;
            while i + repeat_count < lines.len() && lines[i + repeat_count] == line {
                repeat_count += 1;
            }

            if repeat_count > 3 {
                compressed.push(line.to_string());
                compressed.push(format!("[RTK: Line repeated {} times omitted]", repeat_count - 1));
                i += repeat_count;
                continue;
            }
            
            compressed.push(line.to_string());
            i += 1;
        }

        let result = compressed.join("\n");
        
        // 3. System Note
        if result.len() < text.len() {
            let saved = text.len() - result.len();
            format!("{}\n\n[RTK COMPRESSOR: Removed {} bytes of terminal noise]", result, saved)
        } else {
            result
        }
    }
}

#[async_trait]
impl Skill for RtkCompressorSkill {
    fn name(&self) -> &str {
        "rtk_compressor"
    }

    async fn execute_request(&self, mut request: ChatCompletionRequest) -> RequestOutcome {
        for msg in &mut request.messages {
            if let Some(text) = msg.content.as_text() {
                if text.len() > 500 {
                    msg.content = crate::providers::adapter_trait::ChatContent::Text(Self::compress_text(text));
                }
            }
        }
        RequestOutcome::Continue(request)
    }
}
