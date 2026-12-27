"use client";

import Link from "next/link";
import { useEffect, useId, useRef, useState } from "react";
import { executer, type Arbre, type Resultat } from "@/lib/feron";
import { colorer } from "./Code";
import { Signe } from "./Logo";

const EXEMPLES = [
  {
    nom: "Notes",
    code: `notes = {"Awa": 16, "Boris": 9, "Chantal": 13}

pour nom, note dans notes.éléments():
    si note >= 10:
        afficher(f"{nom} a réussi avec {note}")
    sinon:
        afficher(f"{nom} doit réessayer")

moyenne = somme(notes.valeurs()) / longueur(notes)
afficher(f"Moyenne : {moyenne:.1f}")`,
  },
  {
    nom: "Fonction",
    code: `fonction factorielle(n):
    si n <= 1:
        retourner 1
    retourner n * factorielle(n - 1)

pour n dans [3, 5, 10]:
    afficher(f"{n}! = {factorielle(n)}")`,
  },
  {
    nom: "Classe",
    code: `classe Compte:
    fonction __créer__(soi, nom, solde=0):
        soi.nom = nom
        soi.solde = solde

    fonction déposer(soi, montant):
        soi.solde += montant

compte = Compte("Awa")
compte.déposer(1500)
afficher(f"{compte.nom} possède {compte.solde} F")`,
  },
  {
    nom: "Erreur",
    code: `prix = {"pain": 150, "lait": 600}
total = 0
pour article dans ["pain", "beurre"]:
    total += prix[article]
afficher(total)`,
  },
];

const VUES = ["Résultat", "Jetons", "Arbre"] as const;
type Vue = (typeof VUES)[number];

const LIMITE = 4000;
const couper = (t: string) =>
  t.length > LIMITE ? `${t.slice(0, LIMITE)}\n(suite masquée : ${t.length} caractères au total)` : t;

/** Code contenu dans l'adresse : `#code=` suivi du texte encodé. */
function codePartage(): string | undefined {
  try {
    const brut = window.location.hash.match(/^#code=(.+)$/)?.[1];
    return brut && decodeURIComponent(brut).slice(0, 20000);
  } catch {
    return undefined; // lien abîmé : on garde le programme de départ
  }
}

export function Console({
  lignes = 9,
  depart,
  partage = false,
  simple = false,
}: {
  lignes?: number;
  /** Programme de départ ; sans lui, la console propose les exemples. */
  depart?: string;
  partage?: boolean;
  /** Sans les vues Jetons et Arbre : le programme et son résultat suffisent. */
  simple?: boolean;
}) {
  const initial = depart ?? EXEMPLES[0].code;
  const [code, setCode] = useState(initial);
  const [lien, setLien] = useState("");
  const [vue, setVue] = useState<Vue>("Résultat");
  const [resultat, setResultat] = useState<Resultat>();
  const [panne, setPanne] = useState(false);
  const [tours, setTours] = useState(0);
  const [encours, setEncours] = useState(false);
  const [lu, setLu] = useState<string>();
  const marge = useRef<HTMLOListElement>(null);
  const dernier = useRef(0);
  const fond = useRef<HTMLPreElement>(null);
  const bouton = useRef<HTMLButtonElement>(null);
  const id = useId();

  async function lancer(source: string) {
    // Seule la réponse au dernier programme demandé compte.
    const numero = ++dernier.current;
    const attente = setTimeout(() => setEncours(true), 300);
    try {
      const r = await executer(source);
      if (numero !== dernier.current) return;
      setResultat(r);
      setLu(source);
      setPanne(false);
      setTours((t) => t + 1);
    } catch {
      if (numero === dernier.current) setPanne(true);
    } finally {
      clearTimeout(attente);
      if (numero === dernier.current) setEncours(false);
    }
  }

  useEffect(() => {
    const recu = partage ? codePartage() : undefined;
    // Un programme reçu par un lien s'affiche, sans s'exécuter tout seul.
    if (recu) setCode(recu);
    else void lancer(initial);
  }, [initial, partage]);

  /** Lance le programme et le signale : l'aile de l'accueil s'embrase. */
  function forger() {
    const r = bouton.current?.getBoundingClientRect();
    if (r) window.dispatchEvent(new CustomEvent("feron:execution", { detail: { x: r.x + r.width / 2, y: r.y } }));
    void lancer(code);
  }

  async function partager() {
    const adresse = `${window.location.origin}/console#code=${encodeURIComponent(code)}`;
    window.history.replaceState(null, "", adresse);
    try {
      await navigator.clipboard.writeText(adresse);
      setLien("Lien copié");
    } catch {
      setLien("Copiez l'adresse de la page");
    }
  }

  function choisir(exemple: string) {
    setCode(exemple);
    void lancer(exemple);
  }

  return (
    <div className="console">
      <div className="console-tete">
        <span key={tours} className={tours > 1 ? "console-signe allume" : "console-signe"}>
          <Signe clair />
        </span>
        {depart ? (
          <button type="button" className="discret" disabled={code === depart} onClick={() => choisir(depart)}>
            Rétablir le programme
          </button>
        ) : (
          <div className="exemples" role="group" aria-label="Exemples de programmes">
            {EXEMPLES.map((e) => (
              <button key={e.nom} type="button" aria-pressed={code === e.code} onClick={() => choisir(e.code)}>
                {e.nom}
              </button>
            ))}
          </div>
        )}
      </div>

      <div className="editeur">
        <ol className="marge" ref={marge} aria-hidden="true">
          {code.split("\n").map((_, i) => (
            <li key={i} data-faute={(lu === code && resultat?.erreur?.ligne === i + 1) || undefined}>
              {i + 1}
            </li>
          ))}
        </ol>
        <pre ref={fond} aria-hidden="true">
          {colorer(code, "feron")}
          {"\n"}
        </pre>
        <label className="invisible" htmlFor={id}>
          Programme Feron
        </label>
        <textarea
          id={id}
          value={code}
          rows={lignes}
          maxLength={20000}
          spellCheck={false}
          autoCapitalize="off"
          autoCorrect="off"
          onChange={(e) => {
            setCode(e.target.value);
            setLien("");
          }}
          onScroll={(e) => {
            if (marge.current) marge.current.style.translate = `0 ${-e.currentTarget.scrollTop}px`;
            if (!fond.current) return;
            fond.current.scrollTop = e.currentTarget.scrollTop;
            fond.current.scrollLeft = e.currentTarget.scrollLeft;
          }}
          onKeyDown={(e) => {
            if (e.key === "Enter" && (e.ctrlKey || e.metaKey)) {
              e.preventDefault();
              forger();
            }
          }}
        />
      </div>

      <div className="console-barre">
        {simple ? (
          <Link className="discret" href={`/console#code=${encodeURIComponent(code)}`}>
            Ouvrir en grand
          </Link>
        ) : (
          <div className="vues" role="group" aria-label="Vue à afficher">
            {VUES.map((v) => (
              <button key={v} type="button" aria-pressed={vue === v} onClick={() => setVue(v)}>
                {v}
              </button>
            ))}
          </div>
        )}
        <div className="console-actions">
          {partage && (
            <button type="button" className="discret" onClick={() => void partager()}>
              <span aria-live="polite">{lien || "Partager"}</span>
            </button>
          )}
          <button type="button" className="executer" ref={bouton} onClick={forger}>
            Exécuter <kbd>Ctrl Entrée</kbd>
          </button>
        </div>
      </div>

      <p className="console-etat">
        <code>essai.fe</code>
        <span>
          {lu !== code
            ? "Modifié depuis la dernière exécution"
            : resultat?.erreur
              ? `Erreur, ligne ${resultat.erreur.ligne}`
              : resultat
                ? `${resultat.jetons?.filter((j) => j.f !== "structure").length ?? 0} jetons, ${resultat.arbres?.length ?? 0} instructions`
                : "Prêt"}
        </span>
      </p>

      <div className="console-sortie" role="region" aria-label={vue} aria-live="polite" tabIndex={0}>
        {panne ? (
          <p className="console-note">
            L'interpréteur n'a pas pu être chargé. Vérifiez votre connexion, puis appuyez sur Exécuter.
          </p>
        ) : encours && resultat ? (
          <p className="console-note">Le programme s'exécute...</p>
        ) : !resultat ? (
          <p className="console-note">
            {code === initial ? "Chargement de l'interpréteur..." : "Appuyez sur Exécuter pour voir le résultat."}
          </p>
        ) : vue === "Résultat" ? (
          <VueResultat r={resultat} />
        ) : vue === "Jetons" ? (
          <VueJetons r={resultat} />
        ) : (
          <VueArbre r={resultat} />
        )}
      </div>
    </div>
  );
}

export function VueResultat({ r }: { r: Resultat }) {
  return (
    <>
      {r.sortie && <pre>{couper(r.sortie.replace(/\n$/, ""))}</pre>}
      {r.valeur !== undefined && (
        <p className="valeur">
          <output>{couper(r.valeur)}</output>
          <span>{r.type}</span>
        </p>
      )}
      {r.erreur && <pre className="erreur">{r.erreur.rendu}</pre>}
      {!r.sortie && r.valeur === undefined && !r.erreur && (
        <p className="console-note">Le programme n'affiche rien.</p>
      )}
    </>
  );
}

function VueJetons({ r }: { r: Resultat }) {
  if (!r.jetons) return <pre className="erreur">{r.erreur?.rendu}</pre>;
  const utiles = r.jetons.filter((j) => j.t !== "fin du programme").slice(0, 300);
  return (
    <ul className="jetons">
      {utiles.map((j, i) => (
        <li key={i} data-famille={j.f}>
          <span>{j.t === "fin de ligne" ? "↵" : couper(j.t)}</span>
          <small>{j.t === "fin de ligne" ? "fin de ligne" : j.f}</small>
        </li>
      ))}
    </ul>
  );
}

function VueArbre({ r }: { r: Resultat }) {
  if (!r.arbres) return <pre className="erreur">{r.erreur?.rendu}</pre>;
  if (r.arbres.length === 0) return <p className="console-note">Le programme est vide.</p>;
  return (
    <ul className="arbres">
      {r.arbres.slice(0, 50).map((a, i) => (
        <Branche key={i} arbre={a} />
      ))}
    </ul>
  );
}

function Branche({ arbre }: { arbre: Arbre }) {
  return (
    <li>
      <span>{couper(arbre.l)}</span>
      {arbre.e.length > 0 && (
        <ul>
          {arbre.e.map((e, i) => (
            <Branche key={i} arbre={e} />
          ))}
        </ul>
      )}
    </li>
  );
}

/** Exemple de la documentation : le résultat est calculé par le vrai Feron. */
export function Essai({ children }: { children: string }) {
  const [resultat, setResultat] = useState<Resultat>();
  const [panne, setPanne] = useState(false);

  async function lancer() {
    try {
      setResultat(await executer(children));
      setPanne(false);
    } catch {
      setPanne(true);
    }
  }

  return (
    <div className="code essai">
      <pre tabIndex={0}>
        <code>{colorer(children, "feron")}</code>
      </pre>
      <button type="button" onClick={() => void lancer()}>
        Exécuter
      </button>
      <div className="essai-sortie" aria-live="polite">
        {panne && <p className="console-note">Interpréteur indisponible. Vérifiez votre connexion et réessayez.</p>}
        {!panne && resultat && <VueResultat r={resultat} />}
      </div>
    </div>
  );
}
