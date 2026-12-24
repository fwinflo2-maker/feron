import type { ReactNode } from "react";
import { SommaireDocs, SuiteDocs } from "@/components/Cadre";
import { Ancres, Recherche } from "@/components/Recherche";

export default function Docs({ children }: { children: ReactNode }) {
  return (
    <div className="cadre docs">
      <div className="docs-cote">
        <Recherche />
        <SommaireDocs />
      </div>
      <div>
        <article className="doc">{children}</article>
        <SuiteDocs />
        <Ancres />
      </div>
    </div>
  );
}
