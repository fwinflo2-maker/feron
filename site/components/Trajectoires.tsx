"use client";

import Link from "next/link";
import { useEffect, useState, type CSSProperties } from "react";
import { GENERATIONS, PASSAGES, STATUTS, type Avancee, type Generation } from "@/lib/generations";
import { cellule } from "@/app/docs/_tableau";

// Cinq trajectoires parallèles. Un point vaut une réalisation, à la version qui
// l'a publiée ; un carré vaut un critère. Tout vient de la feuille de route.

const VERSIONS = [...new Set(GENERATIONS.flatMap((g) => g.disponible.flatMap((p) => p.version ?? [])))].sort((a, b) => a.localeCompare(b, "fr", { numeric: true }));
const COLONNES = VERSIONS.length + 2;
const ORDRE: Avancee[] = ["rempli", "partie", "manque"];
const courte = (v: string) => v.replace(/\.0$/, "");
const compte = (g: Generation, a: Avancee) => g.criteres.filter((c) => c.etat === a).length;
/** La ligne d'une version dans la grille des liens : la première colonne porte les noms. */
const colonne = (v: string) => VERSIONS.indexOf(v) + 2;

const LIENS = [
  { vers: [1, 2], col: colonne("0.5.0"), nom: "Compatibilité et programmes anciens" },
  { vers: [3, 4], col: COLONNES + 1, nom: "Version 1" },
];

export function Trajectoires() {
  const [choix, setChoix] = useState(0);
  const [version, setVersion] = useState<string | null>(null);
  const g = GENERATIONS[choix];
  const passage = PASSAGES[choix];
  const faits = g.disponible.filter((p) => !version || p.version === version);

  // Une porte de génération, plus haut, ouvre sa trajectoire ici.
  useEffect(() => {
    const ouvrir = (e: Event) => {
      setChoix((e as CustomEvent<number>).detail);
      setVersion(null);
    };
    window.addEventListener("feron:generation", ouvrir);
    return () => window.removeEventListener("feron:generation", ouvrir);
  }, []);

  function choisir(i: number, v: string | null = null) {
    setChoix(i);
    setVersion(v);
  }

  return (
    <div className="trajectoires" style={{ "--colonnes": COLONNES } as CSSProperties}>
      <div className="trajets">
        <div className="trajet-tete" aria-hidden="true">
          <span />
          {VERSIONS.map((v) => (
            <span key={v}>{courte(v)}</span>
          ))}
          <span className="long">en cours</span>
          <span className="long">à venir</span>
          <span className="long">critères</span>
        </div>
        <div className="liens" aria-hidden="true">
          {LIENS.map((l) => (
            <i key={l.nom} data-vif={choix === 0 || l.vers.includes(choix) || undefined} style={{ gridColumn: l.col, gridRow: `1 / ${Math.max(...l.vers) + 2}` }}>
              <b>{l.nom}</b>
            </i>
          ))}
        </div>
        {GENERATIONS.map((x, i) => (
          <div key={x.id} className="trajet" data-statut={x.statut} data-choisi={i === choix || undefined} onClick={() => i !== choix && choisir(i)}>
            <button type="button" className="trajet-nom" aria-pressed={i === choix} aria-controls="trajectoire" onClick={() => choisir(i)}>
              <strong>{x.nom}</strong>
              <span className="statut" data-statut={x.statut}>
                {STATUTS[x.statut].nom}
              </span>
            </button>
            {VERSIONS.map((v) => {
              const n = x.disponible.filter((p) => p.version === v).length;
              return (
                <span key={v} className="etape">
                  {n > 0 && (
                    <button
                      type="button"
                      tabIndex={i === choix ? 0 : -1}
                      aria-label={`${x.nom}, version ${v} : ${n} réalisation${n > 1 ? "s" : ""}`}
                      aria-pressed={i === choix && version === v}
                      onClick={(e) => {
                        e.stopPropagation();
                        choisir(i, i === choix && version === v ? null : v);
                      }}
                    >
                      {Array.from({ length: n }, (_, k) => (
                        <i key={k} />
                      ))}
                    </button>
                  )}
                </span>
              );
            })}
            <span className="etape" data-genre="developpement">
              {x.developpement.map((p) => (
                <i key={p.texte} />
              ))}
            </span>
            <span className="etape" data-genre="avenir">
              {x.avenir.map((p) => (
                <i key={p.texte} />
              ))}
            </span>
            <span className="criteres" role="img" aria-label={`${x.criteres.length} critères : ${compte(x, "rempli")} remplis, ${compte(x, "partie")} en partie, ${compte(x, "manque")} pas encore`}>
              {ORDRE.flatMap((a) => x.criteres.filter((c) => c.etat === a).map((c) => <i key={c.texte} data-etat={a} />))}
            </span>
          </div>
        ))}
      </div>

      <ul className="legende" aria-label="Légende">
        <li><i />Publié</li>
        <li data-genre="developpement"><i />En cours</li>
        <li data-genre="avenir"><i />À venir</li>
        <li data-critere="rempli"><i />Critère rempli</li>
        <li data-critere="partie"><i />En partie</li>
        <li data-critere="manque"><i />Pas encore</li>
      </ul>

      <section className="trajectoire" id="trajectoire" key={g.id} aria-label={g.nom} data-statut={g.statut}>
        <div className="trajectoire-vision">
          <h3>{cellule(g.titre)}</h3>
          <p>{cellule(g.vision)}</p>
          <p className="depend">
            {choix === 0 ? (
              "Les quatre autres s'appuient sur elle. Elles avancent déjà, sans l'attendre."
            ) : (
              <>
                Pour être terminée, elle attend : <strong>{passage[1].toLowerCase()}</strong>. {passage[2]}
              </>
            )}
          </p>
          <Link href={`/docs/feuille-de-route#${g.id}`}>
            Tous les critères<span className="invisible"> : {g.nom}</span>
          </Link>
        </div>
        <div>
          <h4>
            {version ? `Publié dans la ${version}` : "Déjà publié"}
            {version && (
              <button type="button" className="discret" onClick={() => setVersion(null)}>
                Tout voir
              </button>
            )}
          </h4>
          <ul className="faits" tabIndex={0} aria-label="Réalisations publiées">
            {faits.toReversed().map((p) => (
              <li key={p.texte}>
                {p.lien ? <Link href={p.lien}>{cellule(p.texte)}</Link> : cellule(p.texte)}
                {p.version && !version && <small>{p.version}</small>}
              </li>
            ))}
          </ul>
        </div>
        <div>
          {g.developpement.length > 0 && (
            <>
              <h4>En cours</h4>
              <ul>
                {g.developpement.map((p) => (
                  <li key={p.texte}>{cellule(p.texte)}</li>
                ))}
              </ul>
            </>
          )}
          <h4>À venir</h4>
          <ul>
            {g.avenir.map((p) => (
              <li key={p.texte}>{cellule(p.texte)}</li>
            ))}
          </ul>
          <h4>Critères</h4>
          <p>{ORDRE.filter((a) => compte(g, a)).map((a) => `${compte(g, a)} ${{ rempli: compte(g, a) > 1 ? "remplis" : "rempli", partie: "en partie", manque: "pas encore" }[a]}`).join(", ")}, sur {g.criteres.length}.</p>
        </div>
      </section>
    </div>
  );
}
