const BASE_URL = "http://127.0.0.1:4823";

async function request<T>(path: string, init?: RequestInit): Promise<T> {
  const res = await fetch(`${BASE_URL}${path}`, {
    headers: { "Content-Type": "application/json" },
    ...init,
  });
  if (!res.ok) {
    const body = await res.text();
    throw new Error(`${res.status} ${res.statusText}: ${body}`);
  }
  return res.json() as Promise<T>;
}

export interface Provider {
  id: string;
  name: string;
  enabled: boolean;
  adapter_type: string;
  config: Record<string, unknown>;
  priority: number;
}

export interface NewProvider {
  name: string;
  adapter_type: string;
  config: Record<string, unknown>;
  priority?: number;
}

export interface RoutingPolicy {
  id: string;
  name: string;
  rules: unknown[];
}

export interface NewRoutingPolicy {
  name: string;
  rules: unknown[];
}

export interface Skill {
  id: string;
  name: string;
  enabled: boolean;
  config: Record<string, unknown>;
  position: number;
}

export interface RequestRow {
  id: string;
  timestamp: string;
  provider_id: string | null;
  model: string | null;
  tokens_original: number;
  tokens_processed: number;
  tokens_saved: number;
  cost_cents: number;
  latency_ms: number;
  status: string;
  cache_hit: boolean;
  retry_count: number;
}

export interface UsageSummary {
  total_requests: number;
  tokens_original: number;
  tokens_processed: number;
  tokens_saved: number;
  cost_cents: number;
  cache_hits: number;
  cache_hit_ratio: number;
}

export interface DailyUsage {
  day: string;
  model: string;
  total_tokens: number;
  total_cost: number;
}

export interface SystemInfo {
  username: string;
  hostname: string;
}

export interface CacheEntry {
  key: string;
  tokens_saved: number;
  created_at: string;
  accessed_at: string;
  ttl_seconds: number | null;
}

export interface ModelInfo {
  provider_id: string;
  model_id: string;
  capabilities: string[];
}

export const api = {
  health: () => request<{ status: string }>("/health"),
  models: () => request<{ object: string; data: ModelInfo[] }>("/v1/models"),

  providers: {
    list: () => request<Provider[]>("/v1/admin/providers"),
    create: (input: NewProvider) =>
      request<Provider>("/v1/admin/providers", {
        method: "POST",
        body: JSON.stringify(input),
      }),
    setEnabled: (id: string, enabled: boolean) =>
      request<{ ok: boolean }>(`/v1/admin/providers/${id}/enabled`, {
        method: "PUT",
        body: JSON.stringify({ enabled }),
      }),
    remove: (id: string) =>
      request<{ ok: boolean }>(`/v1/admin/providers/${id}`, { method: "DELETE" }),
  },

  routingPolicies: {
    list: () => request<RoutingPolicy[]>("/v1/admin/routing-policies"),
    create: (input: NewRoutingPolicy) =>
      request<RoutingPolicy>("/v1/admin/routing-policies", {
        method: "POST",
        body: JSON.stringify(input),
      }),
    remove: (id: string) =>
      request<{ ok: boolean }>(`/v1/admin/routing-policies/${id}`, { method: "DELETE" }),
  },

  skills: {
    list: () => request<Skill[]>("/v1/admin/skills"),
    create: (name: string) =>
      request<Skill>("/v1/admin/skills", {
        method: "POST",
        body: JSON.stringify({ name }),
      }),
    setEnabled: (id: string, enabled: boolean) =>
      request<{ ok: boolean }>(`/v1/admin/skills/${id}/enabled`, {
        method: "PUT",
        body: JSON.stringify({ enabled }),
      }),
    updatePositions: (ordered_ids: string[]) =>
      request<{ ok: boolean }>("/v1/admin/skills/positions", {
        method: "PUT",
        body: JSON.stringify({ ordered_ids }),
      }),
  },

  requests: {
    list: () => request<RequestRow[]>("/v1/admin/requests"),
  },

  analytics: {
    summary: () => request<UsageSummary>("/v1/admin/analytics/summary"),
    daily: () => request<DailyUsage[]>("/v1/admin/analytics/daily"),
    fallbacks: () => request<RequestRow[]>("/v1/admin/analytics/fallbacks"),
  },

  system: {
    info: () => request<SystemInfo>("/v1/admin/system"),
  },

  cache: {
    list: () => request<CacheEntry[]>("/v1/admin/cache"),
    purge: () => request<{ purged: number }>("/v1/admin/cache/purge", { method: "POST" }),
  },
};
