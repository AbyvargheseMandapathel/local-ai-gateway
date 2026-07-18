import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import { api } from "../api/client";
import { Card } from "../components/Card";

export default function Cache() {
  const qc = useQueryClient();
  const entries = useQuery({ queryKey: ["cache"], queryFn: api.cache.list });

  const purgeMutation = useMutation({
    mutationFn: api.cache.purge,
    onSuccess: () => qc.invalidateQueries({ queryKey: ["cache"] }),
  });

  return (
    <div className="flex flex-col gap-6">
      <div className="flex items-center justify-between">
        <h1 className="text-xl font-semibold text-neutral-100">Cache</h1>
        <button
          className="rounded-md border border-rose-800 px-3 py-1.5 text-sm text-rose-400 hover:bg-rose-950"
          onClick={() => purgeMutation.mutate()}
          disabled={purgeMutation.isPending}
        >
          Purge all
        </button>
      </div>

      <Card>
        <div className="flex flex-col gap-2">
          {entries.data?.map((e) => (
            <div
              key={e.key}
              className="flex items-center justify-between rounded-md border border-neutral-800 px-4 py-3 text-sm"
            >
              <span className="truncate font-mono text-xs text-neutral-400">{e.key}</span>
              <span className="text-neutral-500">saved {e.tokens_saved} tok</span>
              <span className="text-neutral-500">{new Date(e.created_at).toLocaleString()}</span>
            </div>
          ))}
          {entries.data?.length === 0 && (
            <p className="text-sm text-neutral-500">Cache empty.</p>
          )}
        </div>
      </Card>
    </div>
  );
}
