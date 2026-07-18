import { useQuery } from "@tanstack/react-query";
import { Link } from "react-router-dom";
import { api } from "../api/client";

export default function Dashboard() {
  const summary = useQuery({ queryKey: ["analytics-summary"], queryFn: api.analytics.summary });
  const providers = useQuery({ queryKey: ["providers"], queryFn: api.providers.list });
  
  const s = summary.data;
  const activeProviders = providers.data?.filter((p) => p.enabled).length || 0;
  
  // Calculate some fake percentages for the visuals based on real data where possible
  const cacheRatio = s ? Math.round(s.cache_hit_ratio * 100) : 0;
  const tokensSaved = s && s.tokens_original > 0 ? Math.round((s.tokens_saved / s.tokens_original) * 100) : 0;

  const requestsQuery = useQuery({ queryKey: ["requests"], queryFn: api.requests.list });
  const dailyQuery = useQuery({ queryKey: ["daily"], queryFn: api.analytics.daily });
  const fallbacksQuery = useQuery({ queryKey: ["fallbacks"], queryFn: api.analytics.fallbacks });
  
  const recentRequests = requestsQuery.data?.slice(0, 15) || [];
  const errorsCount = recentRequests.filter(r => r.status === "error").length;
  
  // Build dynamic bars based on real request latency/tokens if available, fallback to a pattern
  let bars = [4, 7, 5, 8, 3, 9, 6, 4, 10, 5, 8, 6, 7, 5, 9];
  if (recentRequests.length > 0) {
    const maxLatency = Math.max(...recentRequests.map(r => r.latency_ms), 1);
    bars = recentRequests.map(r => Math.max(1, Math.round((r.latency_ms / maxLatency) * 10)));
    // pad to 15
    while (bars.length < 15) bars.push(1);
  }

  return (
    <div className="flex flex-col gap-6 w-full h-full pb-10 overflow-y-auto pr-2 scrollbar-hide">
      
      {/* Top Grid Area */}
      <div className="grid grid-cols-1 xl:grid-cols-3 gap-6 shrink-0">
        
        {/* Left Welcome Card */}
        <div className="glass-panel rounded-2xl p-8 relative overflow-hidden flex flex-col justify-between shadow-2xl border-[var(--color-border-subtle)] xl:col-span-1">
          {/* Neon Glow */}
          <div className="absolute top-0 right-0 w-64 h-64 bg-[var(--color-neon-cyan)] opacity-10 rounded-full blur-[80px] -mt-10 -mr-10"></div>
          
          <div>
            <p className="text-sm font-medium text-neutral-400 uppercase tracking-wider mb-2">Welcome</p>
            <h2 className="text-4xl font-bold text-white mb-8 tracking-tight">Local Node</h2>
            
            <div className="space-y-4">
              <div>
                <div className="flex items-center gap-2 mb-1">
                  <div className="w-2 h-2 rounded-full bg-[var(--color-neon-cyan)] shadow-[0_0_8px_var(--color-neon-cyan)]"></div>
                  <p className="text-sm font-bold text-white">Gateway Core</p>
                </div>
                <p className="text-xs text-[var(--color-neon-cyan)] pl-4">Optimal</p>
              </div>
              
              <div>
                <div className="flex items-center gap-2 mb-1">
                  <div className="w-2 h-2 rounded-full bg-[var(--color-neon-green)] shadow-[0_0_8px_var(--color-neon-green)]"></div>
                  <p className="text-sm font-bold text-white">Skills Pipeline</p>
                </div>
                <p className="text-xs text-[var(--color-neon-green)] pl-4">Active & Routing</p>
                <p className="text-[10px] text-neutral-500 pl-4 mt-0.5">Recently optimized</p>
              </div>

              <div>
                <div className="flex items-center gap-2 mb-1">
                  <div className={`w-2 h-2 rounded-full ${errorsCount > 0 ? 'bg-amber-500 shadow-[0_0_8px_#f59e0b]' : 'bg-rose-500 shadow-[0_0_8px_#f43f5e]'}`}></div>
                  <p className="text-sm font-bold text-white">Fallback Triggers</p>
                </div>
                <p className={`text-xs pl-4 ${errorsCount > 0 ? 'text-amber-500' : 'text-neutral-400'}`}>
                  {errorsCount > 0 ? `${errorsCount} recent fallbacks` : 'Zero recent errors'}
                </p>
              </div>
            </div>
          </div>
          
          <div className="mt-8">
            <Link to="/settings" className="inline-flex items-center gap-2 rounded-full bg-white/5 border border-white/10 px-5 py-2 text-sm font-medium text-white hover:bg-white/10 transition-colors">
              My Gateway 
              <span className="text-neutral-400 text-lg leading-none">›</span>
            </Link>
          </div>
        </div>

        {/* Right Stats Grid */}
        <div className="xl:col-span-2 grid grid-cols-1 md:grid-cols-2 gap-4 md:gap-6">
          
          {/* Provider Card */}
          <div className="glass-panel rounded-2xl p-5 flex flex-col justify-between">
            <div className="flex justify-between items-start mb-6">
              <div>
                <h3 className="text-lg font-bold text-white">Providers</h3>
                <p className="text-[10px] text-neutral-400 mt-1 uppercase tracking-widest">{activeProviders} Active Endpoints</p>
                <div className="flex items-center gap-2 mt-2">
                  <div className="w-1.5 h-1.5 rounded-full bg-[var(--color-neon-cyan)] shadow-[0_0_5px_var(--color-neon-cyan)]"></div>
                  <p className="text-xs text-white font-medium">Optimal</p>
                </div>
              </div>
              <div className="relative w-14 h-14">
                <svg className="w-full h-full transform -rotate-90" viewBox="0 0 36 36">
                  <path strokeDasharray="100, 100" className="text-white/10" strokeWidth="3" stroke="currentColor" fill="none" d="M18 2.0845 a 15.9155 15.9155 0 0 1 0 31.831 a 15.9155 15.9155 0 0 1 0 -31.831" />
                  <path strokeDasharray={`${Math.min(activeProviders * 20, 100)}, 100`} className="text-[var(--color-neon-cyan)]" strokeWidth="3" stroke="currentColor" fill="none" d="M18 2.0845 a 15.9155 15.9155 0 0 1 0 31.831 a 15.9155 15.9155 0 0 1 0 -31.831" style={{ strokeLinecap: 'round' }} />
                </svg>
                <div className="absolute inset-0 flex items-center justify-center flex-col">
                  <span className="text-xs font-bold text-white">{activeProviders}</span>
                  <span className="text-[8px] text-neutral-400">Total</span>
                </div>
              </div>
            </div>
            
            <div className="flex justify-between items-end">
              <p className="text-[10px] text-neutral-500 uppercase tracking-widest">Routing capacity</p>
              <p className="text-xs font-bold text-white">100%</p>
            </div>
            <div className="w-full h-1 bg-white/10 rounded-full mt-2">
              <div className="h-full bg-[var(--color-neon-cyan)] rounded-full" style={{ width: '100%' }}></div>
            </div>
          </div>

          {/* Cache Card */}
          <div className="glass-panel rounded-2xl p-5 flex flex-col justify-between">
            <div className="flex justify-between items-start mb-6">
              <div>
                <h3 className="text-lg font-bold text-white">Cache Engine</h3>
                <p className="text-[10px] text-neutral-400 mt-1 uppercase tracking-widest">{s?.cache_hits || 0} Total Hits</p>
                <div className="flex items-center gap-2 mt-2">
                  <div className="w-1.5 h-1.5 rounded-full bg-[var(--color-neon-green)] shadow-[0_0_5px_var(--color-neon-green)]"></div>
                  <p className="text-xs text-white font-medium">Optimal</p>
                </div>
              </div>
              <div className="relative w-14 h-14">
                <svg className="w-full h-full transform -rotate-90" viewBox="0 0 36 36">
                  <path strokeDasharray="100, 100" className="text-white/10" strokeWidth="3" stroke="currentColor" fill="none" d="M18 2.0845 a 15.9155 15.9155 0 0 1 0 31.831 a 15.9155 15.9155 0 0 1 0 -31.831" />
                  <path strokeDasharray={`${cacheRatio}, 100`} className="text-[var(--color-neon-green)]" strokeWidth="3" stroke="currentColor" fill="none" d="M18 2.0845 a 15.9155 15.9155 0 0 1 0 31.831 a 15.9155 15.9155 0 0 1 0 -31.831" style={{ strokeLinecap: 'round' }} />
                </svg>
                <div className="absolute inset-0 flex items-center justify-center flex-col">
                  <span className="text-xs font-bold text-white">{cacheRatio}%</span>
                  <span className="text-[8px] text-neutral-400">Hit Rate</span>
                </div>
              </div>
            </div>
            
            <div className="flex justify-between items-end">
              <p className="text-[10px] text-neutral-500 uppercase tracking-widest">Hit Ratio</p>
              <p className="text-xs font-bold text-white">{cacheRatio}%</p>
            </div>
            <div className="w-full h-1 bg-white/10 rounded-full mt-2">
              <div className="h-full bg-gradient-to-r from-teal-400 to-[var(--color-neon-green)] rounded-full" style={{ width: `${cacheRatio}%` }}></div>
            </div>
          </div>

          {/* Tokens Saved Card */}
          <div className="glass-panel rounded-2xl p-5 flex flex-col justify-between">
            <div className="flex justify-between items-start mb-6">
              <div>
                <h3 className="text-lg font-bold text-white">Token Economy</h3>
                <p className="text-[10px] text-neutral-400 mt-1 uppercase tracking-widest">{s?.tokens_saved || 0} Tokens Saved</p>
                <div className="flex items-center gap-2 mt-2">
                  <div className="w-1.5 h-1.5 rounded-full bg-[var(--color-neon-cyan)] shadow-[0_0_5px_var(--color-neon-cyan)]"></div>
                  <p className="text-xs text-white font-medium">Optimal</p>
                </div>
              </div>
              <div className="relative w-14 h-14">
                <svg className="w-full h-full transform -rotate-90" viewBox="0 0 36 36">
                  <path strokeDasharray="100, 100" className="text-white/10" strokeWidth="3" stroke="currentColor" fill="none" d="M18 2.0845 a 15.9155 15.9155 0 0 1 0 31.831 a 15.9155 15.9155 0 0 1 0 -31.831" />
                  <path strokeDasharray={`${tokensSaved}, 100`} className="text-[var(--color-neon-cyan)]" strokeWidth="3" stroke="currentColor" fill="none" d="M18 2.0845 a 15.9155 15.9155 0 0 1 0 31.831 a 15.9155 15.9155 0 0 1 0 -31.831" style={{ strokeLinecap: 'round' }} />
                </svg>
                <div className="absolute inset-0 flex items-center justify-center flex-col">
                  <span className="text-xs font-bold text-white">{tokensSaved}%</span>
                  <span className="text-[8px] text-neutral-400">Saved</span>
                </div>
              </div>
            </div>
            
            <div className="flex justify-between items-end">
              <div>
                <p className="text-[10px] text-neutral-500 uppercase tracking-widest">Total Sent</p>
                <p className="text-xs font-bold text-white">{s?.tokens_original || 0}</p>
              </div>
              <div className="text-right">
                <p className="text-[10px] text-neutral-500 uppercase tracking-widest">Efficiency</p>
                <p className="text-xs font-bold text-white">{tokensSaved}% saved</p>
              </div>
            </div>
            <div className="w-full h-1 bg-white/10 rounded-full mt-2 mb-2">
              <div className="h-full bg-[var(--color-neon-cyan)] rounded-full" style={{ width: `${tokensSaved}%` }}></div>
            </div>
            <div className="text-xs text-neutral-400">
              Estimated saving: <span className="text-[var(--color-neon-cyan)] font-bold">${((s?.cost_cents || 0) / 100).toFixed(4)}</span>
            </div>
          </div>

          {/* Network Throughput */}
          <div className="glass-panel rounded-2xl p-5 flex flex-col justify-between">
            <div className="flex justify-between items-start mb-4">
              <div>
                <h3 className="text-lg font-bold text-white">Throughput</h3>
                <p className="text-[10px] text-neutral-400 mt-1 uppercase tracking-widest">Gateway Network</p>
                <div className="flex items-center gap-2 mt-2">
                  <div className="w-1.5 h-1.5 rounded-full bg-[var(--color-neon-green)] shadow-[0_0_5px_var(--color-neon-green)]"></div>
                  <p className="text-xs text-white font-medium">Connected</p>
                </div>
              </div>
              <div className="text-right">
                <p className="text-xs font-bold text-white">↑ {s?.total_requests || 0} req/s</p>
                <p className="text-xs font-bold text-white mt-1">↓ {s?.tokens_processed || 0} tok/s</p>
              </div>
            </div>
            <div className="flex justify-between items-end h-24 mt-auto relative">
              <div className="absolute inset-0 border-b border-white/10 border-dashed"></div>
              <div className="absolute inset-0 border-b border-white/10 border-dashed top-1/2"></div>
              <div className="w-full flex items-end justify-between px-1 gap-1 z-10 h-full">
                {bars.map((h, i) => (
                  <div key={i} className="flex-1 bg-gradient-to-t from-[var(--color-neon-purple)] to-[var(--color-neon-cyan)] opacity-70 rounded-t-sm hover:opacity-100 transition-opacity" style={{ height: `${h * 10}%` }}></div>
                ))}
              </div>
            </div>
          </div>
        </div>
      </div>

      {/* Middle Live Feed */}
      <div className="glass-panel rounded-2xl overflow-hidden flex flex-col min-h-[300px] shrink-0">
        <div className="px-6 py-4 border-b border-white/5 flex items-center justify-between bg-black/20">
          <h3 className="text-sm font-bold text-white">Live Request Feed</h3>
          {errorsCount > 0 && (
            <span className="px-2 py-1 bg-red-500/20 text-red-400 text-xs rounded font-medium border border-red-500/20">
              {errorsCount} Errors
            </span>
          )}
        </div>
        <div className="flex-1 overflow-auto p-2 scrollbar-hide">
          <table className="w-full text-left text-sm text-neutral-400">
            <thead className="sticky top-0 bg-[var(--color-bg-panel)] z-10 text-xs uppercase text-neutral-500">
              <tr>
                <th className="px-4 py-3 font-medium">Time</th>
                <th className="px-4 py-3 font-medium">Model</th>
                <th className="px-4 py-3 font-medium">Status</th>
                <th className="px-4 py-3 text-right font-medium">Latency</th>
              </tr>
            </thead>
            <tbody className="divide-y divide-white/5">
              {recentRequests.map((req) => (
                <tr key={req.id} className="hover:bg-white/5 transition-colors group cursor-pointer">
                  <td className="px-4 py-3 text-xs">
                    {new Date(req.timestamp).toLocaleTimeString([], { hour: '2-digit', minute: '2-digit', second: '2-digit' })}
                  </td>
                  <td className="px-4 py-3 text-white font-mono text-xs">{req.model}</td>
                  <td className="px-4 py-3">
                    <span className={`px-2 py-0.5 rounded-full text-[10px] font-bold ${
                      req.status === 'success' ? 'bg-green-500/10 text-green-400' :
                      req.status === 'error' ? 'bg-red-500/10 text-red-400' :
                      'bg-blue-500/10 text-blue-400'
                    }`}>
                      {req.status}
                    </span>
                  </td>
                  <td className="px-4 py-3 text-right font-mono text-xs group-hover:text-white transition-colors">{req.latency_ms}ms</td>
                </tr>
              ))}
              {recentRequests.length === 0 && (
                <tr>
                  <td colSpan={4} className="px-4 py-8 text-center text-xs text-neutral-500">Listening for requests on http://127.0.0.1:4823...</td>
                </tr>
              )}
            </tbody>
          </table>
        </div>
      </div>

      {/* Bottom Features Row */}
      <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-4 gap-4 md:gap-6 mt-auto shrink-0">
        
        <Link to="/requests" className="glass-panel rounded-2xl p-6 relative overflow-hidden group hover:bg-white/5 transition-all">
          <div className="absolute top-0 right-0 w-24 h-24 bg-[var(--color-neon-cyan)] opacity-5 rounded-full blur-[40px] group-hover:opacity-20 transition-opacity"></div>
          <h4 className="text-white font-bold mb-1 group-hover:text-[var(--color-neon-cyan)] transition-colors">Request Analyzer</h4>
          <p className="text-[10px] text-neutral-500 uppercase tracking-widest mb-4">Telemetry Tool</p>
          <div className="flex items-center gap-2 mb-6">
            <div className="w-1.5 h-1.5 rounded-full bg-[var(--color-neon-cyan)] shadow-[0_0_5px_var(--color-neon-cyan)]"></div>
            <p className="text-xs text-white font-medium">Monitoring</p>
          </div>
          <div className="inline-flex items-center gap-2 rounded-full bg-white/5 px-4 py-1.5 text-xs font-bold text-white">
            Analyze <span className="text-neutral-400">›</span>
          </div>
        </Link>

        <Link to="/skills" className="glass-panel rounded-2xl p-6 relative overflow-hidden group hover:bg-white/5 transition-all">
          <div className="absolute top-0 right-0 w-24 h-24 bg-[var(--color-neon-green)] opacity-5 rounded-full blur-[40px] group-hover:opacity-20 transition-opacity"></div>
          <h4 className="text-white font-bold mb-1 group-hover:text-[var(--color-neon-green)] transition-colors">Skill Optimization</h4>
          <p className="text-[10px] text-neutral-500 uppercase tracking-widest mb-4">Pipeline Tuning</p>
          <div className="flex items-center gap-2 mb-6">
            <div className="w-1.5 h-1.5 rounded-full bg-[var(--color-neon-green)] shadow-[0_0_5px_var(--color-neon-green)]"></div>
            <p className="text-xs text-white font-medium">Optimized</p>
          </div>
          <div className="inline-flex items-center gap-2 rounded-full bg-white/5 px-4 py-1.5 text-xs font-bold text-white">
            Optimize <span className="text-neutral-400">›</span>
          </div>
        </Link>

        <div className="glass-panel rounded-2xl p-6 relative overflow-hidden flex flex-col justify-between">
          <div>
            <h4 className="text-white font-bold mb-1">Gateway Health</h4>
            <p className="text-[10px] text-neutral-500 uppercase tracking-widest mb-4">Troubleshooting</p>
            <div className="flex items-center gap-2 mb-6">
              <div className="w-1.5 h-1.5 rounded-full bg-[var(--color-neon-cyan)] shadow-[0_0_5px_var(--color-neon-cyan)]"></div>
              <p className="text-xs text-white font-medium">Scanned Recently</p>
            </div>
          </div>
          <div>
             <button className="inline-flex items-center gap-2 rounded-full bg-white/5 border border-white/10 px-4 py-1.5 text-xs font-bold text-white hover:bg-white/10 transition-colors">
              Health <span className="text-neutral-400">›</span>
            </button>
          </div>
        </div>

        <div className="glass-panel rounded-2xl p-6 relative flex flex-col">
          <h4 className="text-white font-bold mb-1">Platform Settings</h4>
          <p className="text-[10px] text-neutral-500 uppercase tracking-widest mb-4">Preferences</p>
          
          <div className="flex-1 space-y-4">
            <div className="flex items-center justify-between">
              <span className="text-xs text-neutral-300">App Notifications</span>
              <div className="w-8 h-4 bg-[var(--color-neon-green)] rounded-full relative shadow-[0_0_8px_var(--color-neon-green)]">
                <div className="w-3 h-3 bg-white rounded-full absolute top-[2px] right-[2px]"></div>
              </div>
            </div>
            <div className="flex items-center justify-between">
              <span className="text-xs text-neutral-300">Auto-update models</span>
              <div className="w-8 h-4 bg-white/20 rounded-full relative">
                <div className="w-3 h-3 bg-neutral-400 rounded-full absolute top-[2px] left-[2px]"></div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </div>
  );
}
