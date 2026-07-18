import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { api } from "../api/client";
import { Card } from "../components/Card";

export default function Providers() {
  const qc = useQueryClient();
  const providers = useQuery({ queryKey: ["providers"], queryFn: api.providers.list });

  const [name, setName] = useState("");
  const [adapterType, setAdapterType] = useState("openai");
  const [apiKey, setApiKey] = useState("");
  const [baseUrl, setBaseUrl] = useState("");

  const createMutation = useMutation({
    mutationFn: api.providers.create,
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ["providers"] });
      setName("");
      setApiKey("");
      setBaseUrl("");
    },
  });

  const toggleMutation = useMutation({
    mutationFn: ({ id, enabled }: { id: string; enabled: boolean }) =>
      api.providers.setEnabled(id, enabled),
    onSuccess: () => qc.invalidateQueries({ queryKey: ["providers"] }),
  });

  const removeMutation = useMutation({
    mutationFn: api.providers.remove,
    onSuccess: () => qc.invalidateQueries({ queryKey: ["providers"] }),
  });

  return (
    <div className="flex flex-col gap-6">
      <h1 className="text-xl font-semibold text-neutral-100">Providers</h1>

      <Card title="Add provider">
        <form
          className="flex flex-wrap items-end gap-3"
          onSubmit={(e) => {
            e.preventDefault();
            createMutation.mutate({
              name,
              adapter_type: adapterType,
              config: { api_key: apiKey, base_url: baseUrl },
            });
          }}
        >
          <div className="flex flex-col gap-1">
            <label className="text-xs text-neutral-500">Name</label>
            <input
              className="rounded-md border border-neutral-700 bg-neutral-950 px-3 py-1.5 text-sm text-neutral-100"
              value={name}
              onChange={(e) => setName(e.target.value)}
              required
            />
          </div>
          <div className="flex flex-col gap-1">
            <label className="text-xs text-neutral-500">Adapter type</label>
            <select
              className="rounded-md border border-neutral-700 bg-neutral-950 px-3 py-1.5 text-sm text-neutral-100"
              value={adapterType}
              onChange={(e) => setAdapterType(e.target.value)}
            >
              <option value="openai">openai</option>
              <option value="anthropic">anthropic (Claude)</option>
              <option value="mock">mock</option>
              <option value="huggingface">huggingface</option>
            </select>
          </div>
          <div className="flex flex-col gap-1">
            <label className="text-xs text-neutral-500">API key</label>
            <input
              className="rounded-md border border-neutral-700 bg-neutral-950 px-3 py-1.5 text-sm text-neutral-100"
              type="password"
              value={apiKey}
              onChange={(e) => setApiKey(e.target.value)}
            />
          </div>
          <div className="flex flex-col gap-1">
            <label className="text-xs text-neutral-500">Base URL (optional)</label>
            <input
              className="rounded-md border border-neutral-700 bg-neutral-950 px-3 py-1.5 text-sm text-neutral-100"
              type="text"
              placeholder="https://api.openai.com/v1"
              value={baseUrl}
              onChange={(e) => setBaseUrl(e.target.value)}
            />
          </div>
          <button
            type="submit"
            className="rounded-md bg-indigo-600 px-4 py-1.5 text-sm font-medium text-white hover:bg-indigo-500"
            disabled={createMutation.isPending}
          >
            Add
          </button>
        </form>
      </Card>

      <Card title="Configured providers">
        <div className="flex flex-col gap-2">
          {providers.data?.map((p) => (
            <div
              key={p.id}
              className="flex items-center justify-between rounded-md border border-neutral-800 px-4 py-3"
            >
              <div>
                <p className="text-sm font-medium text-neutral-100">{p.name}</p>
                <p className="text-xs text-neutral-500">
                  {p.adapter_type} · priority {p.priority}
                  {typeof p.config?.base_url === "string" && ` · ${p.config.base_url}`}
                </p>
              </div>
              <div className="flex items-center gap-3">
                <label className="flex items-center gap-2 text-xs text-neutral-400">
                  <input
                    type="checkbox"
                    checked={p.enabled}
                    onChange={(e) =>
                      toggleMutation.mutate({ id: p.id, enabled: e.target.checked })
                    }
                  />
                  enabled
                </label>
                <button
                  className="text-xs text-rose-400 hover:text-rose-300"
                  onClick={() => removeMutation.mutate(p.id)}
                >
                  remove
                </button>
              </div>
            </div>
          ))}
          {providers.data?.length === 0 && (
            <p className="text-sm text-neutral-500">
              No providers configured yet. Please add a provider to start routing requests.
            </p>
          )}
        </div>
      </Card>
    </div>
  );
}
