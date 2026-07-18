use async_trait::async_trait;
use base64::engine::general_purpose;
use base64::Engine;
use image::{ImageBuffer, Rgb};
use std::io::Cursor;

use crate::providers::adapter_trait::{
    ChatCompletionRequest, ChatContent, ChatContentPart, ImageUrl,
};
use crate::skills::skill_trait::{RequestOutcome, Skill};

#[derive(Default)]
pub struct OmniGlyphSkill {}

impl OmniGlyphSkill {
    pub fn new() -> Self {
        Self {}
    }

    fn calculate_image_tokens(width: u32, height: u32) -> u32 {
        let w_patches = (width as f32 / 28.0).ceil() as u32;
        let h_patches = (height as f32 / 28.0).ceil() as u32;
        w_patches * h_patches + 4
    }

    fn render_text_to_base64_png(text: &str) -> Option<String> {
        let width = 1568;
        let chars_per_line = width / 6;
        let lines = (text.len() as u32 / chars_per_line) + 1;
        let height = std::cmp::max(28, lines * 10);
        
        let height = ((height as f32 / 28.0).ceil() * 28.0) as u32;

        let mut img = ImageBuffer::new(width, height);
        for pixel in img.pixels_mut() {
            *pixel = Rgb([255u8, 255u8, 255u8]);
        }

        // Draw a simulated text pattern for the MVP
        for (i, _) in text.chars().enumerate() {
            let x = (i as u32 % chars_per_line) * 6;
            let y = (i as u32 / chars_per_line) * 10;
            if x < width && y < height {
                img.put_pixel(x, y, Rgb([0u8, 0u8, 0u8]));
            }
        }

        let mut buffer = Cursor::new(Vec::new());
        img.write_to(&mut buffer, image::ImageFormat::Png).ok()?;
        
        let b64 = general_purpose::STANDARD.encode(buffer.into_inner());
        Some(format!("data:image/png;base64,{}", b64))
    }
}

#[async_trait]
impl Skill for OmniGlyphSkill {
    fn name(&self) -> &str {
        "omniglyph"
    }

    async fn execute_request(&self, mut request: ChatCompletionRequest) -> RequestOutcome {
        for msg in &mut request.messages {
            if let Some(text) = msg.content.as_text() {
                if text.len() > 2000 {
                    if let Some(b64_url) = Self::render_text_to_base64_png(text) {
                        msg.content = ChatContent::Parts(vec![
                            ChatContentPart::Text {
                                text: "[OmniGlyph Context Rendered]".to_string()
                            },
                            ChatContentPart::ImageUrl {
                                image_url: ImageUrl { url: b64_url }
                            }
                        ]);
                    }
                }
            }
        }
        RequestOutcome::Continue(request)
    }
}
