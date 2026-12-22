import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";
import { EXEMPLES, NOMBRE_EXEMPLES } from "@/lib/exemples";

export const metadata: Metadata = {
  title: "Exemples",
  description: `${NOMBRE_EXEMPLES} programmes Feron à exécuter et à modifier\u00a0: boutique, facture, bulletin, algorithmes, textes.`,
};

export default function PageExemples() {
  return (
    <div className="page">
      <div className="cadre">
        <h1>Exemples</h1>
        <p>
          {NOMBRE_EXEMPLES} programmes, à exécuter ici ou à modifier dans la console. Les calculs d'une ligne
          s'ouvrent aussi dans l'atelier, qui montre chaque opération.
        </p>
        {EXEMPLES.map(({ groupe, exemples }) => (
          <section className="galerie" key={groupe}>
            <h2>{groupe}</h2>
            <div>
              {exemples.map((e) => (
                <article key={e.id} id={e.id}>
                  <h3>{e.titre}</h3>
                  <p>{e.texte}</p>
                  <Essai>{e.code}</Essai>
                  <p className="galerie-liens">
                    <Link href={`/console#code=${encodeURIComponent(e.code)}`}>Modifier dans la console</Link>
                    {!e.code.includes("\n") && (
                      <Link href={`/atelier#code=${encodeURIComponent(e.code)}`}>Ouvrir dans l'atelier</Link>
                    )}
                  </p>
                </article>
              ))}
            </div>
          </section>
        ))}
      </div>
    </div>
  );
}
