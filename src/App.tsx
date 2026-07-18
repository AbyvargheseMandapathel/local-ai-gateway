import { NavLink, Route, Routes, useLocation } from "react-router-dom";
import Dashboard from "./routes/Dashboard";
import Providers from "./routes/Providers";
import Routing from "./routes/Routing";
import Skills from "./routes/Skills";
import Requests from "./routes/Requests";
import Cache from "./routes/Cache";
import Usage from "./routes/Usage";
import Settings from "./routes/Settings";
import { useQuery } from "@tanstack/react-query";
import { api } from "./api/client";

export default function App() {
  const location = useLocation();
  const systemInfo = useQuery({ queryKey: ["system-info"], queryFn: api.system.info });
  
  const navItems = [
    { path: "/", label: "Dashboard", icon: "❖" },
    { path: "/providers", label: "Providers", icon: "⚡" },
    { path: "/routing", label: "Routing", icon: "⎇" },
    { path: "/skills", label: "Skills", icon: "⟡" },
    { path: "/cache", label: "Cache", icon: "◫" },
    { path: "/usage", label: "Usage", icon: "📊" },
    { path: "/requests", label: "Requests", icon: "≈" },
    { path: "/settings", label: "Settings", icon: "⚙" },
  ];

  const activeLabel = navItems.find((n) => n.path === location.pathname)?.label || "Local Gateway";
  
  const hostname = systemInfo.data?.hostname || "Local Node";
  const username = systemInfo.data?.username || "admin";

  return (
    <div className="flex h-screen w-screen bg-[var(--color-bg-base)] text-neutral-200 font-sans overflow-hidden">
      
      {/* Sidebar */}
      <aside className="w-64 border-r border-[var(--color-border-subtle)] bg-[var(--color-bg-panel)] flex flex-col z-20">
        <div className="p-8">
          <div className="flex items-center gap-3">
            <div className="relative w-8 h-8 rounded-lg bg-gradient-to-br from-[var(--color-neon-cyan)] to-[var(--color-neon-purple)] shadow-[0_0_15px_rgba(0,242,254,0.3)]">
              <div className="absolute inset-[2px] bg-[var(--color-bg-base)] rounded-[6px]"></div>
              <div className="absolute inset-0 flex items-center justify-center font-bold text-white text-xs">AI</div>
            </div>
            <div>
              <h1 className="text-xl font-bold tracking-tighter text-white leading-tight">Local AI</h1>
              <p className="text-[9px] text-[var(--color-neon-cyan)] uppercase tracking-widest font-semibold">Gateway</p>
            </div>
          </div>
        </div>

        <nav className="flex-1 px-4 space-y-2 mt-4">
          {navItems.map((item) => (
            <NavLink
              key={item.path}
              to={item.path}
              className={({ isActive }) =>
                `flex items-center gap-3 px-4 py-3 rounded-xl text-sm transition-all duration-200 font-medium ${
                  isActive
                    ? "bg-white/10 text-white shadow-[inset_2px_0_0_var(--color-neon-cyan)]"
                    : "text-neutral-400 hover:bg-white/5 hover:text-neutral-200"
                }`
              }
            >
              <span className="text-lg opacity-80">{item.icon}</span>
              {item.label}
            </NavLink>
          ))}
        </nav>

        <div className="p-6 mt-auto">
          <div className="glass-panel p-4 rounded-xl relative overflow-hidden">
            <div className="absolute top-0 right-0 w-16 h-16 bg-[var(--color-neon-purple)] opacity-20 blur-2xl"></div>
            <p className="text-xs font-bold text-white mb-1">Need help?</p>
            <p className="text-[10px] text-neutral-400 mb-3">Check the Gateway docs for setup guides.</p>
            <button className="w-full rounded-full bg-[var(--color-neon-cyan)] text-black text-xs font-bold py-2 px-4 shadow-[0_0_15px_rgba(0,242,254,0.4)] hover:shadow-[0_0_25px_rgba(0,242,254,0.6)] transition-all">
              Talk to a professional
            </button>
          </div>
        </div>
      </aside>

      {/* Main Content Area */}
      <div className="flex-1 flex flex-col overflow-hidden relative">
        {/* Subtle background glow effect */}
        <div className="absolute top-[-20%] right-[-10%] w-[60%] h-[60%] rounded-full bg-[var(--color-neon-cyan)] opacity-[0.03] blur-[120px] pointer-events-none"></div>

        {/* Top Header */}
        <header className="flex items-center justify-between px-10 py-8 shrink-0 z-10">
          <div>
            <p className="text-xs text-neutral-500 font-semibold uppercase tracking-widest mb-1">{hostname}</p>
            <h2 className="text-3xl font-bold text-white tracking-tight">{activeLabel}</h2>
          </div>
          <div className="flex items-center gap-6">
             <div className="flex items-center gap-3 bg-white/5 border border-white/10 rounded-full py-2 px-4">
               <span className="text-xs text-neutral-300">Tooltip Mode</span>
               <div className="w-8 h-4 bg-white/20 rounded-full relative cursor-pointer">
                 <div className="w-3 h-3 bg-white rounded-full absolute top-[2px] left-[2px]"></div>
               </div>
             </div>
             <div className="flex items-center gap-3">
               <div className="text-right">
                 <p className="text-xs font-semibold text-white">{username}@local</p>
                 <p className="text-[10px] text-neutral-400">Gateway Admin</p>
               </div>
               <div className="w-10 h-10 rounded-full bg-gradient-to-tr from-purple-500 to-pink-500 border-2 border-white/10 shrink-0 flex items-center justify-center text-white font-bold">{username.charAt(0).toUpperCase()}</div>
             </div>
          </div>
        </header>

        {/* Page Content */}
        <main className="flex-1 overflow-y-auto px-10 pb-10 z-10">
          <Routes>
            <Route path="/" element={<Dashboard />} />
            <Route path="/providers" element={<Providers />} />
            <Route path="/routing" element={<Routing />} />
            <Route path="/skills" element={<Skills />} />
            <Route path="/requests" element={<Requests />} />
            <Route path="/cache" element={<Cache />} />
            <Route path="/usage" element={<Usage />} />
            <Route path="/settings" element={<Settings />} />
          </Routes>
        </main>
      </div>
    </div>
  );
}
