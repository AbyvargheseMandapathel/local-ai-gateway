use chrono::Utc;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::db::schema::MIGRATION_0001;

pub fn open(db_path: &str) -> rusqlite::Result<Connection> {
    let conn = Connection::open(db_path)?;
    conn.execute_batch(MIGRATION_0001)?;
    Ok(conn)
}

// ---------- Providers ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Provider {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub adapter_type: String,
    pub config: Value,
    pub priority: i64,
}

#[derive(Debug, Deserialize)]
pub struct NewProvider {
    pub name: String,
    pub adapter_type: String,
    pub config: Value,
    #[serde(default = "default_priority")]
    pub priority: i64,
}

fn default_priority() -> i64 {
    100
}

pub fn list_providers(conn: &Connection) -> rusqlite::Result<Vec<Provider>> {
    let mut stmt = conn.prepare(
        "SELECT id, name, enabled, adapter_type, config_encrypted, priority FROM providers ORDER BY priority ASC",
    )?;
    let rows = stmt.query_map([], |row| {
        let config_str: String = row.get::<_, Option<String>>(4)?.unwrap_or_else(|| "{}".to_string());
        Ok(Provider {
            id: row.get(0)?,
            name: row.get(1)?,
            enabled: row.get::<_, i64>(2)? != 0,
            adapter_type: row.get(3)?,
            config: serde_json::from_str(&config_str).unwrap_or(Value::Null),
            priority: row.get(5)?,
        })
    })?;
    rows.collect()
}

pub fn create_provider(conn: &Connection, input: NewProvider) -> rusqlite::Result<Provider> {
    let id = uuid::Uuid::new_v4().to_string();
    let now = Utc::now().to_rfc3339();
    let config_str = serde_json::to_string(&input.config).unwrap_or_else(|_| "{}".to_string());
    conn.execute(
        "INSERT INTO providers (id, name, enabled, adapter_type, config_encrypted, priority, created_at, updated_at)
         VALUES (?1, ?2, 1, ?3, ?4, ?5, ?6, ?6)",
        params![id, input.name, input.adapter_type, config_str, input.priority, now],
    )?;
    Ok(Provider {
        id,
        name: input.name,
        enabled: true,
        adapter_type: input.adapter_type,
        config: input.config,
        priority: input.priority,
    })
}

pub fn set_provider_enabled(conn: &Connection, id: &str, enabled: bool) -> rusqlite::Result<usize> {
    conn.execute(
        "UPDATE providers SET enabled = ?1, updated_at = ?2 WHERE id = ?3",
        params![enabled as i64, Utc::now().to_rfc3339(), id],
    )
}

pub fn delete_provider(conn: &Connection, id: &str) -> rusqlite::Result<usize> {
    conn.execute("DELETE FROM providers WHERE id = ?1", params![id])
}

// ---------- Routing policies ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RoutingPolicyRow {
    pub id: String,
    pub name: String,
    pub rules: Value,
}

#[derive(Debug, Deserialize)]
pub struct NewRoutingPolicy {
    pub name: String,
    pub rules: Value,
}

pub fn list_routing_policies(conn: &Connection) -> rusqlite::Result<Vec<RoutingPolicyRow>> {
    let mut stmt = conn.prepare("SELECT id, name, rules_json FROM routing_policies")?;
    let rows = stmt.query_map([], |row| {
        let rules_str: String = row.get(2)?;
        Ok(RoutingPolicyRow {
            id: row.get(0)?,
            name: row.get(1)?,
            rules: serde_json::from_str(&rules_str).unwrap_or(Value::Array(vec![])),
        })
    })?;
    rows.collect()
}

pub fn create_routing_policy(
    conn: &Connection,
    input: NewRoutingPolicy,
) -> rusqlite::Result<RoutingPolicyRow> {
    let id = uuid::Uuid::new_v4().to_string();
    let rules_str = serde_json::to_string(&input.rules).unwrap_or_else(|_| "[]".to_string());
    conn.execute(
        "INSERT INTO routing_policies (id, name, rules_json) VALUES (?1, ?2, ?3)",
        params![id, input.name, rules_str],
    )?;
    Ok(RoutingPolicyRow {
        id,
        name: input.name,
        rules: input.rules,
    })
}

pub fn delete_routing_policy(conn: &Connection, id: &str) -> rusqlite::Result<usize> {
    conn.execute("DELETE FROM routing_policies WHERE id = ?1", params![id])
}

// ---------- Skills ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillRow {
    pub id: String,
    pub name: String,
    pub enabled: bool,
    pub config: Value,
    pub position: i64,
}

pub fn list_skills(conn: &Connection) -> rusqlite::Result<Vec<SkillRow>> {
    let mut stmt =
        conn.prepare("SELECT id, name, enabled, config_json, position FROM skills ORDER BY position ASC")?;
    let rows = stmt.query_map([], |row| {
        let config_str: String = row.get::<_, Option<String>>(3)?.unwrap_or_else(|| "{}".to_string());
        Ok(SkillRow {
            id: row.get(0)?,
            name: row.get(1)?,
            enabled: row.get::<_, i64>(2)? != 0,
            config: serde_json::from_str(&config_str).unwrap_or(Value::Null),
            position: row.get(4)?,
        })
    })?;
    rows.collect()
}

pub fn seed_builtin_skills(conn: &Connection) -> rusqlite::Result<()> {
    let builtins = [
        "cache_lookup",
        "omniglyph",
        "rtk_compressor",
        "compression",
        "prompt_optimizer",
        "context_reducer",
        "json_cleaner",
        "conversation_summarizer",
    ];
    for (i, name) in builtins.iter().enumerate() {
        let exists: Option<String> = conn
            .query_row("SELECT id FROM skills WHERE name = ?1", params![name], |r| r.get(0))
            .optional()?;
        if exists.is_none() {
            conn.execute(
                "INSERT INTO skills (id, name, enabled, config_json, position) VALUES (?1, ?2, 1, '{}', ?3)",
                params![uuid::Uuid::new_v4().to_string(), name, i as i64],
            )?;
        }
    }
    Ok(())
}

pub fn set_skill_enabled(conn: &Connection, id: &str, enabled: bool) -> rusqlite::Result<usize> {
    conn.execute(
        "UPDATE skills SET enabled = ?1 WHERE id = ?2",
        params![enabled as i64, id],
    )
}

pub fn update_skill_positions(conn: &mut Connection, ordered_ids: Vec<String>) -> rusqlite::Result<()> {
    let tx = conn.transaction()?;
    for (i, id) in ordered_ids.into_iter().enumerate() {
        tx.execute(
            "UPDATE skills SET position = ?1 WHERE id = ?2",
            params![i as i64, id],
        )?;
    }
    tx.commit()
}

pub fn create_skill(conn: &Connection, name: &str) -> rusqlite::Result<SkillRow> {
    let id = uuid::Uuid::new_v4().to_string();
    let position: i64 = conn.query_row("SELECT COALESCE(MAX(position), 0) + 1 FROM skills", [], |row| row.get(0)).unwrap_or(0);
    
    conn.execute(
        "INSERT INTO skills (id, name, enabled, config_json, position) VALUES (?1, ?2, 0, '{}', ?3)",
        params![id, name, position],
    )?;

    Ok(SkillRow {
        id,
        name: name.to_string(),
        enabled: false,
        config: serde_json::Value::Object(serde_json::Map::new()),
        position,
    })
}

// ---------- Requests ----------

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RequestRow {
    pub id: String,
    pub timestamp: String,
    pub provider_id: Option<String>,
    pub model: Option<String>,
    pub tokens_original: i64,
    pub tokens_processed: i64,
    pub tokens_saved: i64,
    pub cost_cents: i64,
    pub latency_ms: i64,
    pub status: String,
    pub cache_hit: bool,
    pub retry_count: i64,
}

pub fn insert_request(conn: &Connection, row: &RequestRow) -> rusqlite::Result<()> {
    conn.execute(
        "INSERT INTO requests (id, timestamp, provider_id, model, tokens_original, tokens_processed, tokens_saved, cost_cents, latency_ms, status, cache_hit, retry_count)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        params![
            row.id,
            row.timestamp,
            row.provider_id,
            row.model,
            row.tokens_original,
            row.tokens_processed,
            row.tokens_saved,
            row.cost_cents,
            row.latency_ms,
            row.status,
            row.cache_hit,
            row.retry_count,
        ],
    )?;
    Ok(())
}

pub fn list_requests(conn: &Connection, limit: usize) -> rusqlite::Result<Vec<RequestRow>> {
    let mut stmt = conn.prepare(
        "SELECT id, timestamp, provider_id, model, tokens_original, tokens_processed, tokens_saved, cost_cents, latency_ms, status, cache_hit, retry_count
         FROM requests ORDER BY timestamp DESC LIMIT ?1",
    )?;
    let rows = stmt.query_map(params![limit as i64], |row| {
        Ok(RequestRow {
            id: row.get(0)?,
            timestamp: row.get(1)?,
            provider_id: row.get(2)?,
            model: row.get(3)?,
            tokens_original: row.get(4)?,
            tokens_processed: row.get(5)?,
            tokens_saved: row.get(6)?,
            cost_cents: row.get(7)?,
            latency_ms: row.get(8)?,
            status: row.get(9)?,
            cache_hit: row.get::<_, i64>(10)? != 0,
            retry_count: row.get(11).unwrap_or(0),
        })
    })?;
    rows.collect()
}

// ---------- Analytics ----------

#[derive(Debug, Serialize)]
pub struct UsageSummary {
    pub total_requests: i64,
    pub tokens_original: i64,
    pub tokens_processed: i64,
    pub tokens_saved: i64,
    pub cost_cents: i64,
    pub cache_hits: i64,
    pub cache_hit_ratio: f64,
}

pub fn usage_summary(conn: &Connection) -> rusqlite::Result<UsageSummary> {
    conn.query_row(
        "SELECT
            COUNT(*),
            COALESCE(SUM(tokens_original), 0),
            COALESCE(SUM(tokens_processed), 0),
            COALESCE(SUM(tokens_saved), 0),
            COALESCE(SUM(cost_cents), 0),
            COALESCE(SUM(cache_hit), 0)
         FROM requests",
        [],
        |row| {
            let total_requests: i64 = row.get(0)?;
            let cache_hits: i64 = row.get(5)?;
            let ratio = if total_requests > 0 {
                cache_hits as f64 / total_requests as f64
            } else {
                0.0
            };
            Ok(UsageSummary {
                total_requests,
                tokens_original: row.get(1)?,
                tokens_processed: row.get(2)?,
                tokens_saved: row.get(3)?,
                cost_cents: row.get(4)?,
                cache_hits,
                cache_hit_ratio: ratio,
            })
        },
    )
}

#[derive(Debug, Serialize)]
pub struct DailyUsage {
    pub day: String,
    pub model: String,
    pub total_tokens: i64,
    pub total_cost: i64,
}

pub fn get_daily_usage(conn: &Connection) -> rusqlite::Result<Vec<DailyUsage>> {
    let mut stmt = conn.prepare("SELECT date(timestamp) as day, COALESCE(model, 'unknown'), COALESCE(SUM(tokens_original), 0), COALESCE(SUM(cost_cents), 0) FROM requests GROUP BY day, model ORDER BY day DESC LIMIT 30")?;
    let rows = stmt.query_map([], |row| {
        Ok(DailyUsage {
            day: row.get(0)?,
            model: row.get(1)?,
            total_tokens: row.get(2)?,
            total_cost: row.get(3)?,
        })
    })?;
    rows.collect()
}

pub fn get_fallback_history(conn: &Connection) -> rusqlite::Result<Vec<RequestRow>> {
    let mut stmt = conn.prepare("SELECT id, timestamp, provider_id, model, tokens_original, tokens_processed, tokens_saved, cost_cents, latency_ms, status, cache_hit, retry_count FROM requests WHERE retry_count > 0 OR status = 'error' ORDER BY timestamp DESC LIMIT 20")?;
    let rows = stmt.query_map([], |row| {
        Ok(RequestRow {
            id: row.get(0)?,
            timestamp: row.get(1)?,
            provider_id: row.get(2)?,
            model: row.get(3)?,
            tokens_original: row.get(4)?,
            tokens_processed: row.get(5)?,
            tokens_saved: row.get(6)?,
            cost_cents: row.get(7)?,
            latency_ms: row.get(8)?,
            status: row.get(9)?,
            cache_hit: row.get::<_, i64>(10)? != 0,
            retry_count: row.get(11).unwrap_or(0),
        })
    })?;
    rows.collect()
}

// ---------- Cache ----------

#[derive(Debug, Serialize)]
pub struct CacheEntryRow {
    pub key: String,
    pub tokens_saved: i64,
    pub created_at: String,
    pub accessed_at: String,
    pub ttl_seconds: Option<i64>,
}

pub fn list_cache_entries(conn: &Connection) -> rusqlite::Result<Vec<CacheEntryRow>> {
    let mut stmt = conn.prepare(
        "SELECT key, tokens_saved, created_at, accessed_at, ttl_seconds FROM cache_entries ORDER BY created_at DESC",
    )?;
    let rows = stmt.query_map([], |row| {
        Ok(CacheEntryRow {
            key: row.get(0)?,
            tokens_saved: row.get(1)?,
            created_at: row.get(2)?,
            accessed_at: row.get(3)?,
            ttl_seconds: row.get(4)?,
        })
    })?;
    rows.collect()
}

pub fn purge_cache(conn: &Connection) -> rusqlite::Result<usize> {
    conn.execute("DELETE FROM cache_entries", [])
}
