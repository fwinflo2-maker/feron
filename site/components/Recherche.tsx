"use client";

import { usePathname, useRouter } from "next/navigation";
import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { ancres } from "@/lib/ancres";
import { chercher, preparer, type Partie } from "@/lib/recherche";

type Index = ReturnType<typeof preparer>;
let index: Promise<Index> | undefined;
const charger = () =>
  (index ??= fetch("/recherche.json")
    .then((r) => (r.ok ? (r.json() as Promise<Partie[]>) : Promise.reject(new Error(String(r.status)))))
    .then(preparer)
    .catch((e) => {
      // La prochaine ouverture réessaie.
      index = undefined;
      throw e;
    }));

const IDEES = ["liste", "erreur", "fichier", "COBOL", "dessiner"];

/** Donne une adresse à chaque titre, et va à celui que demande l'adresse de la page. */
export function Ancres() {
  const page = usePathname();
  useEffect(() => {
    const titres = [...document.querySelectorAll<HTMLElement>(".doc h2, .doc h3")];
    const places = ancres(titres.map((t) => t.textContent ?? ""));
    titres.forEach((t, i) => (t.id ||= places[i]));
    const vise = decodeURIComponent(location.hash.slice(1));
    if (vise) document.getElementById(vise)?.scrollIntoView();
  }, [page]);
  return null;
}

export function Recherche() {
  const routeur = useRouter();
  const boite = useRef<HTMLDialogElement>(null);
  const liste = useRef<HTMLUListElement>(null);
  const [demande, setDemande] = useState("");
  const [parties, setParties] = useState<Index>();
  const [panne, setPanne] = useState(false);
  const [choisi, setChoisi] = useState(0);

  const ouvrir = () => {
    if (boite.current?.open) return;
    boite.current?.showModal();
    boite.current?.querySelector("input")?.select();
    setPanne(false);
    charger().then(setParties, () => setPanne(true));
  };

  useEffect(() => {
    const touche = (e: globalThis.KeyboardEvent) => {
      const ecrit = (e.target as HTMLElement).closest?.("input, textarea, select, [contenteditable]");
      if (((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") || (e.key === "/" && !ecrit)) {
        e.preventDefault();
        ouvrir();
      }
    };
    addEventListener("keydown", touche);
    return () => removeEventListener("keydown", touche);
  }, []);

  const trouves = parties ? chercher(parties, demande) : [];
  const changer = (t: string) => {
    setDemande(t);
    setChoisi(0);
  };
  const aller = (href: string) => {
    boite.current?.close();
    // Sur la même page, l'adresse seule change : le navigateur fait défiler.
    if (href.split("#")[0] === location.pathname && href.includes("#")) location.hash = href.split("#")[1];
    else routeur.push(href);
  };
  const clavier = (e: KeyboardEvent) => {
    const pas = { ArrowDown: 1, ArrowUp: -1 }[e.key];
    if (pas && trouves.length) {
      e.preventDefault();
      const suivant = (choisi + pas + trouves.length) % trouves.length;
      setChoisi(suivant);
      liste.current?.children[suivant]?.scrollIntoView({ block: "nearest" });
    } else if (e.key === "Enter" && trouves[choisi]) {
      e.preventDefault();
      aller(trouves[choisi].href);
    }
  };

  let etat = "";
  if (panne) etat = "L'index n'a pas pu être chargé. Vérifiez votre connexion, puis rouvrez la recherche.";
  else if (demande.trim() && !parties) etat = "Chargement…";
  else if (demande.trim() && !trouves.length) etat = `Rien pour « ${demande.trim()} ». Essayez un mot plus court, ou un seul mot.`;

  return (
    <>
      <button type="button" className="chercher" onClick={ouvrir} aria-haspopup="dialog">
        <Loupe />
        <span>Rechercher</span>
        <kbd aria-hidden="true">Ctrl K</kbd>
      </button>
      <dialog ref={boite} className="recherche" aria-label="Rechercher dans la documentation" onClick={(e) => e.target === e.currentTarget && boite.current?.close()}>
        <div className="recherche-in">
          <div className="recherche-champ">
            <Loupe />
            <input
              type="text"
              role="combobox"
              aria-label="Rechercher dans la documentation"
              aria-expanded={trouves.length > 0}
              aria-controls="trouves"
              aria-activedescendant={trouves.length ? `trouve-${choisi}` : undefined}
              aria-autocomplete="list"
              placeholder="Un mot, une fonction, une erreur"
              autoComplete="off"
              spellCheck={false}
              value={demande}
              onChange={(e) => changer(e.target.value)}
              onKeyDown={clavier}
            />
            <button type="button" onClick={() => boite.current?.close()}>
              Fermer
            </button>
          </div>
          <p className={etat ? "recherche-etat" : "invisible"} role="status">
            {etat || (trouves.length ? `${trouves.length} résultats` : "")}
          </p>
          {!demande.trim() && !panne && (
            <div className="recherche-idees">
              {IDEES.map((m) => (
                <button
                  key={m}
                  type="button"
                  onClick={() => {
                    changer(m);
                    boite.current?.querySelector("input")?.focus();
                  }}
                >
                  {m}
                </button>
              ))}
            </div>
          )}
          <ul id="trouves" role="listbox" aria-label="Résultats" ref={liste} hidden={!trouves.length}>
            {trouves.map((r, i) => (
              <li key={r.href} id={`trouve-${i}`} role="option" aria-selected={i === choisi} onMouseMove={() => i !== choisi && setChoisi(i)} onClick={() => aller(r.href)}>
                <strong>{r.titre}</strong>
                {r.titre !== r.page && <small>{r.page}</small>}
                <span>{r.extrait.map(([t, vu], k) => (vu ? <mark key={k}>{t}</mark> : t))}</span>
              </li>
            ))}
          </ul>
        </div>
      </dialog>
    </>
  );
}

function Loupe() {
  return (
    <svg width="18" height="18" viewBox="0 0 18 18" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" aria-hidden="true">
      <circle cx="7.5" cy="7.5" r="5.5" />
      <path d="m12 12 4 4" />
    </svg>
  );
}
