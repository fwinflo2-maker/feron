import type { ReactNode } from "react";
import { SommaireDocs, SuiteDocs } from "@/components/Cadre";

export default function Docs({ children }: { children: ReactNode }) {
  return (
    <div className="cadre docs">
      <SommaireDocs />
      <div>
        <article className="doc">{children}</article>
        <SuiteDocs />
      </div>
    </div>
  );
}
