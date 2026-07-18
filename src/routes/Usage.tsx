import { useQuery } from "@tanstack/react-query";
import { api } from "../api/client";

export default function Usage() {
  const dailyQuery = useQuery({ queryKey: ["daily"], queryFn: api.analytics.daily });
  const fallbacksQuery = useQuery({ queryKey: ["fallbacks"], queryFn: api.analytics.fallbacks });

  return (
    <div className="flex flex-col gap-6 w-full h-full pb-10">
      <div className="grid grid-cols-1 xl:grid-cols-2 gap-6">
        
        {/* Daily Token Usage */}
        <div className="glass-panel rounded-2xl p-8 relative overflow-hidden shadow-2xl flex flex-col">
          <div className="flex justify-between items-center mb-6">
            <div>
              <h4 className="text-white font-bold text-xl">Daily Token Usage</h4>
              <p className="text-[10px] text-neutral-500 uppercase tracking-widest mt-1">By Model</p>
            </div>
            <div className="w-10 h-10 rounded-full bg-[var(--color-neon-cyan)]/10 flex items-center justify-center">
              <span className="text-[var(--color-neon-cyan)] text-lg">📊</span>
            </div>
          </div>
          
          <div className="flex-1 overflow-x-auto">
            <table className="w-full text-left text-sm text-neutral-400">
              <thead className="text-xs uppercase bg-white/5 text-neutral-500 border-b border-white/10">
                <tr>
                  <th className="px-4 py-3 rounded-tl-lg font-medium tracking-widest">Date</th>
                  <th className="px-4 py-3 font-medium tracking-widest">Model</th>
                  <th className="px-4 py-3 text-right font-medium tracking-widest">Tokens</th>
                  <th className="px-4 py-3 text-right rounded-tr-lg font-medium tracking-widest">Est. Cost</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-white/5">
                {(dailyQuery.data || []).map((row, i) => (
                  <tr key={i} className="hover:bg-white/5 transition-colors">
                    <td className="px-4 py-3 text-white font-medium">{row.day}</td>
                    <td className="px-4 py-3 text-[var(--color-neon-cyan)] text-xs font-mono">{row.model}</td>
                    <td className="px-4 py-3 text-right text-white">{row.total_tokens.toLocaleString()}</td>
                    <td className="px-4 py-3 text-right text-neutral-400">${(row.total_cost / 100).toFixed(4)}</td>
                  </tr>
                ))}
                {(!dailyQuery.data || dailyQuery.data.length === 0) && (
                  <tr>
                    <td colSpan={4} className="px-4 py-8 text-center text-xs text-neutral-500">No usage data recorded yet.</td>
                  </tr>
                )}
              </tbody>
            </table>
          </div>
        </div>

        {/* Fallback History */}
        <div className="glass-panel rounded-2xl p-8 relative overflow-hidden shadow-2xl flex flex-col">
          <div className="flex justify-between items-center mb-6">
            <div>
              <h4 className="text-white font-bold text-xl">Fallback History</h4>
              <p className="text-[10px] text-neutral-500 uppercase tracking-widest mt-1">Automatic Reroutes</p>
            </div>
            <div className="w-10 h-10 rounded-full bg-amber-500/10 flex items-center justify-center">
              <span className="text-amber-500 text-lg">⚠️</span>
            </div>
          </div>
          
          <div className="flex-1 overflow-x-auto">
            <table className="w-full text-left text-sm text-neutral-400">
              <thead className="text-xs uppercase bg-white/5 text-neutral-500 border-b border-white/10">
                <tr>
                  <th className="px-4 py-3 rounded-tl-lg font-medium tracking-widest">Timestamp</th>
                  <th className="px-4 py-3 font-medium tracking-widest">Model / Provider</th>
                  <th className="px-4 py-3 font-medium tracking-widest">Status</th>
                  <th className="px-4 py-3 text-right rounded-tr-lg font-medium tracking-widest">Retries</th>
                </tr>
              </thead>
              <tbody className="divide-y divide-white/5">
                {(fallbacksQuery.data || []).map((row) => (
                  <tr key={row.id} className="hover:bg-white/5 transition-colors">
                    <td className="px-4 py-3 text-xs text-neutral-300">
                      {new Date(row.timestamp).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })}
                    </td>
                    <td className="px-4 py-3">
                      <div className="text-[var(--color-neon-purple)] text-xs font-mono mb-0.5">{row.model}</div>
                      <div className="text-[10px] text-neutral-500">{row.provider_id}</div>
                    </td>
                    <td className="px-4 py-3">
                      <span className={`px-2 py-0.5 rounded-full text-[10px] font-bold ${row.status === 'error' ? 'bg-rose-500/20 text-rose-400 border border-rose-500/30' : 'bg-amber-500/20 text-amber-500 border border-amber-500/30'}`}>
                        {row.status}
                      </span>
                    </td>
                    <td className="px-4 py-3 text-right font-bold text-white">{row.retry_count}</td>
                  </tr>
                ))}
                {(!fallbacksQuery.data || fallbacksQuery.data.length === 0) && (
                  <tr>
                    <td colSpan={4} className="px-4 py-8 text-center text-xs text-neutral-500">No fallbacks recorded. Gateway is stable.</td>
                  </tr>
                )}
              </tbody>
            </table>
          </div>
        </div>

      </div>
    </div>
  );
}
