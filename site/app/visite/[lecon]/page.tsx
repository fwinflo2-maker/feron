import type { Metadata } from "next";
import Link from "next/link";
import { notFound } from "next/navigation";
import { Console } from "@/components/Console";
import { LECONS } from "@/lib/visite";

type Props = { params: Promise<{ lecon: string }> };

export const dynamicParams = false;
export const generateStaticParams = () => LECONS.map((l) => ({ lecon: l.id }));

export async function generateMetadata({ params }: Props): Promise<Metadata> {
  const { lecon } = await params;
  const trouvee = LECONS.find((l) => l.id === lecon);
  return { title: trouvee && `${trouvee.titre}, visite guidée`, description: trouvee?.texte[0] };
}

export default async function PageLecon({ params }: Props) {
  const { lecon } = await params;
  const i = LECONS.findIndex((l) => l.id === lecon);
  if (i < 0) notFound();
  const { titre, texte, code, essayez } = LECONS[i];
  const avant = LECONS[i - 1];
  const apres = LECONS[i + 1];
  return (
    <div className="cadre visite">
      <div className="lecon">
        <nav aria-label="Leçons de la visite guidée">
          <ol className="etapes">
            {LECONS.map((l, n) => (
              <li key={l.id}>
                <Link
                  href={`/visite/${l.id}`}
                  title={l.titre}
                  aria-label={`Leçon ${n + 1}, ${l.titre}`}
                  aria-current={n === i ? "step" : undefined}
                  className={n < i ? "passee" : undefined}
                >
                  {n + 1}
                </Link>
              </li>
            ))}
          </ol>
        </nav>
        <h1>{titre}</h1>
        {texte.map((t) => (
          <p key={t}>{t}</p>
        ))}
        <p className="essayez">
          <strong>À vous</strong>
          {essayez}
        </p>
        <div className="actions">
          {apres ? (
            <Link className="bouton" href={`/visite/${apres.id}`}>
              Continuer : {apres.titre.toLowerCase()}
            </Link>
          ) : (
            <Link className="bouton" href="/docs/instructions">
              Approfondir dans la documentation
            </Link>
          )}
          {avant && (
            <Link className="bouton contour sur-blanc" href={`/visite/${avant.id}`}>
              Revenir
            </Link>
          )}
        </div>
      </div>
      <Console key={lecon} depart={code} lignes={12} />
    </div>
  );
}
