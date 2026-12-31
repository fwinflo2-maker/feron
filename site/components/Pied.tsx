"use client";

import Link from "next/link";
import { usePathname } from "next/navigation";
import { useEffect, useRef, useState, type CSSProperties, type FormEvent } from "react";
import { Signe } from "@/components/Logo";
import { executer } from "@/lib/feron";
import { DEPOT, DOCS, VERSION } from "@/lib/site";

const DEPART = '"Feron"';
const ESSAIS = ['"votre prénom"', "2 ** 10", '"fer" * 3', "trier([3, 1, 2])"];
const LONGUEUR = 26;

type Lien = { href: string; titre: string };

/** Pages de la documentation, avec leur titre du sommaire ; une page retirée disparaît aussi d'ici. */
const docs = (...noms: string[]): Lien[] =>
  noms.flatMap((nom) => DOCS.filter((d) => d.href === (nom ? `/docs/${nom}` : "/docs")));

const COLONNES: { besoin: string; liens: Lien[] }[] = [
  {
    besoin: "Découvrir",
    liens: [
      { href: "/decouvrir", titre: "L'identité de Feron" },
      { href: "/pourquoi", titre: "Pourquoi Feron" },
      { href: "/visite", titre: "Visite guidée" },
      { href: "/exemples", titre: "Exemples" },
      ...docs("premier-projet", "comparaison", "faq"),
    ],
  },
  {
    besoin: "Construire",
    liens: [
      { href: "/atlas", titre: "Atlas, sites web et 3D" },
      { href: "/docs/ide", titre: "Feron IDE" },
      { href: "/construire", titre: "Projets et outils" },
      { href: "/telecharger", titre: "Télécharger Feron" },
      { href: "/console", titre: "Console" },
      ...docs("projets", "commandes", "python", "autres-langages"),
    ],
  },
  {
    besoin: "Vérifier un détail",
    liens: [
      { href: "/docs", titre: "Toute la documentation" },
      ...docs("mots-cles", "fonctions-fournies", "erreurs", "grammaire", "glossaire"),
    ],
  },
  {
    besoin: "Technologie",
    liens: [
      { href: "/technologie", titre: "L'état du moteur" },
      { href: "/atelier", titre: "Atelier" },
      ...docs("architecture", "mesures", "vision", "feuille-de-route", "nouveautes"),
      { href: "/#createur", titre: "Créateur" },
      { href: DEPOT, titre: "Code source sur GitHub" },
      { href: `${DEPOT}/issues`, titre: "Signaler un problème" },
    ],
  },
];

/** Nombre de lettres de largeur moyenne que la réponse occupe : un « w » compte plus qu'un « i ». */
function mesurer(texte: string, code: boolean) {
  const police = getComputedStyle(document.documentElement).getPropertyValue(code ? "--mono" : "--titres");
  const dessin = document.createElement("canvas").getContext("2d");
  if (!dessin) return texte.length * 1.5;
  dessin.font = `800 100px ${police}`;
  return Math.max(1, (dessin.measureText(texte).width / 100) * 1.55);
}

/** La grande signature du pied de page est la réponse d'une ligne de Feron. */
function Signature({ sobre }: { sobre: boolean }) {
  const [code, setCode] = useState(DEPART);
  const [reponse, setReponse] = useState({ texte: "Feron", code: false, n: 5 });
  const [erreur, setErreur] = useState("");
  const [forge, setForge] = useState(0);
  const metal = useRef<HTMLDivElement>(null);

  // La première fois qu'on l'atteint, la signature sort de la forge.
  useEffect(() => {
    if (sobre) return;
    const regard = new IntersectionObserver(
      ([e]) => {
        if (!e.isIntersecting) return;
        regard.disconnect();
        setForge((f) => f || 1);
      },
      { threshold: 0.5 },
    );
    regard.observe(metal.current!);
    return () => regard.disconnect();
  }, [sobre]);

  async function forger(source: string) {
    if (!source.trim()) return;
    try {
      const r = await executer(source);
      if (r.erreur) {
        setErreur(r.erreur.rendu);
        return;
      }
      const brut = r.sortie.trim() || r.valeur || "rien";
      const texte = !r.sortie && r.type === "texte" ? brut.slice(1, -1) : brut;
      const ligne = texte.replace(/\s+/g, " ") || " ";
      setErreur("");
      const montre = ligne.length > LONGUEUR ? `${ligne.slice(0, LONGUEUR - 1)}…` : ligne;
      const enCode = !r.sortie && r.type !== "texte";
      setReponse({ texte: montre, code: enCode, n: mesurer(montre, enCode) });
      setForge((f) => f + 1);
    } catch {
      setErreur("L'interpréteur n'a pas pu être chargé. Vérifiez votre connexion et réessayez.");
    }
  }

  function envoyer(e: FormEvent) {
    e.preventDefault();
    void forger(code);
  }

  const lettres = [...reponse.texte];
  return (
    <div className="signature">
      <form onSubmit={envoyer}>
        <label htmlFor="signature">
          <span className="invisible">Ligne de Feron à exécuter, </span>feron&gt;
        </label>
        <input
          id="signature"
          value={code}
          onChange={(e) => setCode(e.target.value)}
          maxLength={200}
          autoComplete="off"
          autoCapitalize="off"
          spellCheck={false}
          aria-describedby="signature-aide"
        />
        <button type="submit" className="executer">
          Exécuter
        </button>
      </form>
      <p className="signature-aide" id="signature-aide">
        Ce qui est écrit en grand est la réponse de cette ligne. Changez-la.
      </p>
      <div className="signature-essais" role="group" aria-label="Lignes à essayer">
        {ESSAIS.map((x) => (
          <button
            key={x}
            type="button"
            onClick={() => {
              setCode(x);
              void forger(x);
            }}
          >
            {x}
          </button>
        ))}
      </div>
      <div aria-live="polite">
        {erreur ? (
          <pre className="erreur" tabIndex={0}>
            {erreur}
          </pre>
        ) : (
          <div
            ref={metal}
            className={`metal${reponse.code ? " code" : ""}${forge ? " chaud" : ""}`}
            style={{ "--n": reponse.n } as CSSProperties}
          >
            <span className="invisible">{reponse.texte}</span>
            {lettres.map((l, i) => (
              <span key={`${forge}-${i}`} style={{ "--rang": i } as CSSProperties} aria-hidden="true">
                {l}
              </span>
            ))}
          </div>
        )}
      </div>
    </div>
  );
}

export function Pied() {
  const chemin = usePathname();
  // Là où l'on lit ou programme déjà, le pied de page reste discret.
  const sobre = /^\/(docs|visite)/.test(chemin);
  return (
    <footer className={sobre ? "pied sobre" : "pied"}>
      <div className="cadre">
        <Signature key={String(sobre)} sobre={sobre} />
        <nav aria-label="Pied de page">
          {COLONNES.map(({ besoin, liens }) => (
            <div key={besoin}>
              <h2>{besoin}</h2>
              <ul>
                {liens.map((l) => (
                  <li key={l.href}>
                    <Link href={l.href}>{l.titre}</Link>
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </nav>
        <div className="pied-fin">
          <p className="pied-auteur">
            <Signe clair />
            <span>
              <strong>Forgé par Winamou Florent</strong>
              <span>Ingénieur en génie logiciel · 2026</span>
            </span>
          </p>
          <p className="pied-marques">
            <Link href="/docs/nouveautes">
              <i aria-hidden="true" />
              Feron {VERSION}
            </Link>
            <a href={`${DEPOT}/blob/main/LICENSE`}>Libre, licence MIT</a>
          </p>
        </div>
      </div>
    </footer>
  );
}
