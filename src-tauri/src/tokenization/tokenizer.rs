// Estimation until vendor-specific tokenizer bindings (tiktoken/HF) are wired in.
pub fn estimate_tokens(text: &str) -> u32 {
    text.split_whitespace().count() as u32
}
