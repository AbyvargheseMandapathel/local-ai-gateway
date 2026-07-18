CREATE TABLE IF NOT EXISTS providers (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  enabled INTEGER NOT NULL DEFAULT 1,
  adapter_type TEXT NOT NULL,
  config_encrypted BLOB,
  priority INTEGER DEFAULT 100,
  created_at TEXT DEFAULT CURRENT_TIMESTAMP,
  updated_at TEXT DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS models (
  provider_id TEXT NOT NULL,
  model_id TEXT NOT NULL,
  capabilities TEXT,
  pricing_estimate TEXT,
  PRIMARY KEY (provider_id, model_id)
);

CREATE TABLE IF NOT EXISTS requests (
  id TEXT PRIMARY KEY,
  timestamp TEXT DEFAULT CURRENT_TIMESTAMP,
  project_id TEXT,
  provider_id TEXT,
  model TEXT,
  prompt_hash TEXT,
  tokens_original INTEGER,
  tokens_processed INTEGER,
  tokens_saved INTEGER,
  cost_cents INTEGER,
  latency_ms INTEGER,
  status TEXT,
  skills_applied_json TEXT,
  cache_hit INTEGER DEFAULT 0,
  retry_count INTEGER DEFAULT 0,
  response_snapshot_json TEXT
);

CREATE TABLE IF NOT EXISTS cache_entries (
  key TEXT PRIMARY KEY,
  response_snapshot_json TEXT,
  tokens_saved INTEGER,
  created_at TEXT DEFAULT CURRENT_TIMESTAMP,
  accessed_at TEXT DEFAULT CURRENT_TIMESTAMP,
  ttl_seconds INTEGER
);

CREATE TABLE IF NOT EXISTS routing_policies (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  rules_json TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS skills (
  id TEXT PRIMARY KEY,
  name TEXT NOT NULL,
  enabled INTEGER NOT NULL DEFAULT 1,
  config_json TEXT,
  position INTEGER DEFAULT 0
);

CREATE TABLE IF NOT EXISTS analytics_events (
  id TEXT PRIMARY KEY,
  type TEXT NOT NULL,
  payload_json TEXT,
  created_at TEXT DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS settings (
  key TEXT PRIMARY KEY,
  value_encrypted BLOB
);

CREATE TABLE IF NOT EXISTS encryption_keys (
  id TEXT PRIMARY KEY,
  metadata_json TEXT
);
