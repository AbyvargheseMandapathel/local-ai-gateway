import { useQuery } from "@tanstack/react-query";
import { api } from "../api/client";
import { Card } from "../components/Card";

export default function Requests() {
  const requests = useQuery({ queryKey: ["requests"], queryFn: api.requests.list });

  return (
    <div className="flex flex-col gap-6">
      <h1 className="text-xl font-semibold text-neutral-100">Requests</h1>

      <Card>
        <div className="overflow-x-auto">
          <table className="w-full text-left text-sm">
            <thead>
              <tr className="border-b border-neutral-800 text-xs text-neutral-500">
                <th className="pb-2 pr-4">Time</th>
                <th className="pb-2 pr-4">Model</th>
                <th className="pb-2 pr-4">Provider</th>
                <th className="pb-2 pr-4">Status</th>
                <th className="pb-2 pr-4">Tokens</th>
                <th className="pb-2 pr-4">Cost (¢)</th>
                <th className="pb-2 pr-4">Latency</th>
                <th className="pb-2">Cache</th>
              </tr>
            </thead>
            <tbody>
              {requests.data?.map((r) => (
                <tr key={r.id} className="border-b border-neutral-900 text-neutral-300">
                  <td className="py-2 pr-4 text-neutral-500">
                    {new Date(r.timestamp).toLocaleString()}
                  </td>
                  <td className="py-2 pr-4">{r.model ?? "-"}</td>
                  <td className="py-2 pr-4">{r.provider_id ?? "-"}</td>
                  <td className="py-2 pr-4">
                    <span className={r.status === "success" ? "text-emerald-400" : "text-rose-400"}>
                      {r.status}
                    </span>
                  </td>
                  <td className="py-2 pr-4">{r.tokens_processed}</td>
                  <td className="py-2 pr-4">{r.cost_cents}</td>
                  <td className="py-2 pr-4">{r.latency_ms}ms</td>
                  <td className="py-2">{r.cache_hit ? "hit" : "-"}</td>
                </tr>
              ))}
            </tbody>
          </table>
          {requests.data?.length === 0 && (
            <p className="py-4 text-sm text-neutral-500">No requests recorded yet.</p>
          )}
        </div>
      </Card>
    </div>
  );
}
