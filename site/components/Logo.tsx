import { useId } from "react";

// L'aile porte (« ferō »), la flamme est le fer chaud : ensemble, un F.
export const AILE =
  "M18 114V58C18 30 40 10 68 10H112C108 26 94 36 76 36H70C54 36 44 46 44 62V88C44 102 34 112 18 114Z";
export const FLAMME =
  "M52 88V74C52 58 62 48 78 48H100C96 62 86 70 72 72C62 74 56 78 52 88Z";

export function Signe({ clair = false, className }: { clair?: boolean; className?: string }) {
  const id = useId();
  return (
    <svg viewBox="12 4 106 116" className={className} aria-hidden="true">
      <defs>
        <linearGradient id={`${id}a`} x1="0" y1="1" x2="1" y2="0">
          <stop offset="0" stopColor={clair ? "#146cb1" : "#0d254c"} />
          <stop offset=".52" stopColor={clair ? "#42a8cb" : "#146cb1"} />
          <stop offset="1" stopColor={clair ? "#d5f0fa" : "#42a8cb"} />
        </linearGradient>
        <linearGradient id={`${id}f`} x1="0" y1="1" x2="1" y2="0">
          <stop offset="0" stopColor="#c8401a" />
          <stop offset="1" stopColor="#ff9a4d" />
        </linearGradient>
      </defs>
      <path d={AILE} fill={`url(#${id}a)`} />
      <path className="flamme" d={FLAMME} fill={`url(#${id}f)`} />
    </svg>
  );
}

export function Logo({ clair = false }: { clair?: boolean }) {
  return (
    <span className="logo">
      <Signe clair={clair} />
      <span>Feron</span>
    </span>
  );
}
