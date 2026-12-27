import type { ReactNode } from "react";
import { morceaux, type Langue } from "@/lib/couleurs";

export type { Langue };

/** Découpe le code en éléments colorés ; le texte est rendu tel quel. */
export function colorer(code: string, langue: Langue): ReactNode[] {
  if (langue === "texte") return [code];
  const rendu: ReactNode[] = [];
  let fin = 0;
  for (const { ou, texte, classe } of morceaux(code, langue)) {
    rendu.push(code.slice(fin, ou));
    rendu.push(
      <span key={ou} className={classe}>
        {texte}
      </span>,
    );
    fin = ou + texte.length;
  }
  rendu.push(code.slice(fin));
  return rendu;
}

export function Code({
  children,
  langue = "feron",
  titre,
}: {
  children: string;
  langue?: Langue;
  titre?: string;
}) {
  return (
    <figure className="code">
      {titre && <figcaption>{titre}</figcaption>}
      <pre tabIndex={0}>
        <code>{colorer(children, langue)}</code>
      </pre>
    </figure>
  );
}
