import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { api } from "../api/client";
import { Card } from "../components/Card";

const DEFAULT_RULES = `[
  { "condition": { "type": "always" }, "action": { "type": "route_to", "provider_id": "mock" } }
]`;

export default function Routing() {
  const qc = useQueryClient();
  const policies = useQuery({ queryKey: ["routing-policies"], queryFn: api.routingPolicies.list });

  const [name, setName] = useState("");
  const [rulesText, setRulesText] = useState(DEFAULT_RULES);
  const [error, setError] = useState<string | null>(null);

  const createMutation = useMutation({
    mutationFn: api.routingPolicies.create,
    onSuccess: () => {
      qc.invalidateQueries({ queryKey: ["routing-policies"] });
      setName("");
      setRulesText(DEFAULT_RULES);
      setError(null);
    },
  });

  const removeMutation = useMutation({
    mutationFn: api.routingPolicies.remove,
    onSuccess: () => qc.invalidateQueries({ queryKey: ["routing-policies"] }),
  });

  return (
    <div className="flex flex-col gap-6">
      <h1 className="text-xl font-semibold text-neutral-100">Routing</h1>

      <Card title="New policy">
        <form
          className="flex flex-col gap-3"
          onSubmit={(e) => {
            e.preventDefault();
            try {
              const rules = JSON.parse(rulesText);
              setError(null);
              createMutation.mutate({ name, rules });
            } catch {
              setError("Rules must be valid JSON (array of { condition, action }).");
            }
          }}
        >
          <div className="flex flex-col gap-1">
            <label className="text-xs text-neutral-500">Policy name</label>
            <input
              className="rounded-md border border-neutral-700 bg-neutral-950 px-3 py-1.5 text-sm text-neutral-100"
              value={name}
              onChange={(e) => setName(e.target.value)}
              required
            />
          </div>
          <div className="flex flex-col gap-1">
            <label className="text-xs text-neutral-500">
              Rules (JSON DSL — condition/action pairs, evaluated top to bottom)
            </label>
            <textarea
              className="h-40 rounded-md border border-neutral-700 bg-neutral-950 px-3 py-2 font-mono text-xs text-neutral-100"
              value={rulesText}
              onChange={(e) => setRulesText(e.target.value)}
            />
          </div>
          {error && <p className="text-xs text-rose-400">{error}</p>}
          <button
            type="submit"
            className="w-fit rounded-md bg-indigo-600 px-4 py-1.5 text-sm font-medium text-white hover:bg-indigo-500"
            disabled={createMutation.isPending}
          >
            Create policy
          </button>
        </form>
      </Card>

      <Card title="Policies">
        <div className="flex flex-col gap-3">
          {policies.data?.map((p) => (
            <div key={p.id} className="rounded-md border border-neutral-800 p-4">
              <div className="mb-2 flex items-center justify-between">
                <p className="text-sm font-medium text-neutral-100">{p.name}</p>
                <button
                  className="text-xs text-rose-400 hover:text-rose-300"
                  onClick={() => removeMutation.mutate(p.id)}
                >
                  remove
                </button>
              </div>
              <pre className="overflow-x-auto rounded bg-neutral-950 p-3 text-xs text-neutral-400">
                {JSON.stringify(p.rules, null, 2)}
              </pre>
            </div>
          ))}
          {policies.data?.length === 0 && (
            <p className="text-sm text-neutral-500">
              No routing policies yet. Without one, every request routes to the mock provider.
            </p>
          )}
        </div>
      </Card>
    </div>
  );
}
