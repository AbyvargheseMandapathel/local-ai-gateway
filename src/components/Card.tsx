import type { ReactNode } from "react";

interface CardProps {
  title?: string;
  children: ReactNode;
  className?: string;
}

export function Card({ title, children, className = "" }: CardProps) {
  return (
    <div className={`glass-panel rounded-2xl p-6 ${className}`}>
      {title && <h3 className="mb-6 text-lg font-bold text-white tracking-tight">{title}</h3>}
      {children}
    </div>
  );
}

export function StatTile({ label, value }: { label: string; value: string | number }) {
  return (
    <div className="glass-panel rounded-xl p-4 flex flex-col justify-between">
      <p className="text-[10px] uppercase tracking-widest text-neutral-400 mb-2">{label}</p>
      <p className="text-2xl font-bold text-white">{value}</p>
    </div>
  );
}
