import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";
import { EXEMPLES } from "@/lib/exemples";

export const metadata: Metadata = {
  title: "Exemples",
  description: "Dix programmes Feron à exécuter et à modifier : calculs du quotidien, logique et textes.",
};

export default function PageExemples() {
  return (
    <div className="page">
      <div className="cadre">
        <h1>Exemples</h1>
        <p>
          Dix programmes courts, à exécuter ici ou à modifier dans la console. Ceux d'une seule expression se
          regardent aussi à l'atelier, calcul par calcul.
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
                      <Link href={`/atelier#code=${encodeURIComponent(e.code)}`}>Voir à l'atelier</Link>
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
