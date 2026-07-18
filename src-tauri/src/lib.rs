pub mod analytics;
pub mod api;
pub mod cache;
pub mod db;
pub mod providers;
pub mod routing;
pub mod security;
pub mod skills;
pub mod tokenization;
pub mod workers;

use std::sync::{Arc, Mutex};

use providers::provider_manager::ProviderManager;
use rusqlite::Connection;
use tauri::Manager;

pub struct AppState {
    pub provider_manager: Mutex<ProviderManager>,
    pub db: Mutex<Connection>,
    pub skills_pipeline: Arc<crate::skills::pipeline::SkillsPipeline>,
}

async fn start_gateway_server(state: Arc<AppState>) {
    let app = api::router(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:4823")
        .await
        .expect("failed to bind local gateway port");
    tracing::info!("Local AI Gateway listening on http://127.0.0.1:4823");
    axum::serve(listener, app)
        .await
        .expect("gateway server crashed");
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .setup(move |app| {
            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
            }

            let data_dir = app
                .path()
                .app_data_dir()
                .expect("failed to resolve app data dir");
            std::fs::create_dir_all(&data_dir).expect("failed to create app data dir");
            let db_path = data_dir.join("gateway.sqlite3");

            let conn = db::repo::open(db_path.to_str().unwrap()).expect("failed to open db");
            db::repo::seed_builtin_skills(&conn).expect("failed to seed builtin skills");

            let mut provider_manager = ProviderManager::new();
            if let Ok(providers) = db::repo::list_providers(&conn) {
                for p in providers {
                    if p.enabled {
                        let api_key = p.config.get("api_key").and_then(|v| v.as_str()).unwrap_or("").to_string();
                        let base_url = p.config.get("base_url").and_then(|v| v.as_str()).map(|s| s.to_string());
                        
                        if p.adapter_type == "openai" {
                            provider_manager.register(Arc::new(crate::providers::adapters::openai::OpenAiAdapter::new(p.id, api_key, base_url)));
                        } else if p.adapter_type == "anthropic" {
                            provider_manager.register(Arc::new(crate::providers::adapters::anthropic::AnthropicAdapter::new(p.id, api_key, base_url)));
                        }
                    }
                }
            }

            let mut skills_list = Vec::new();
            if let Ok(skills) = db::repo::list_skills(&conn) {
                for s in skills {
                    if s.enabled {
                        if s.name == "compression" {
                            skills_list.push(Arc::new(crate::skills::builtins::compression::CompressionSkill) as Arc<dyn crate::skills::skill_trait::Skill>);
                        } else if s.name == "cache_lookup" {
                            skills_list.push(Arc::new(crate::skills::builtins::cache_lookup::CacheLookupSkill::default()) as Arc<dyn crate::skills::skill_trait::Skill>);
                        } else if s.name == "rtk_compressor" {
                            skills_list.push(Arc::new(crate::skills::builtins::rtk::RtkCompressorSkill::new()) as Arc<dyn crate::skills::skill_trait::Skill>);
                        } else if s.name == "omniglyph" {
                            skills_list.push(Arc::new(crate::skills::builtins::omniglyph::OmniGlyphSkill::new()) as Arc<dyn crate::skills::skill_trait::Skill>);
                        }
                    }
                }
            }
            let skills_pipeline = Arc::new(crate::skills::pipeline::SkillsPipeline::new(skills_list));

            let state = Arc::new(AppState {
                provider_manager: Mutex::new(provider_manager),
                db: Mutex::new(conn),
                skills_pipeline,
            });

            tauri::async_runtime::spawn(start_gateway_server(state));

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
