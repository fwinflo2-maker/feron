"use client";

// L'invite : la ligne « feron> » présente sur toutes les pages. Elle ouvre la
// carte du site. Un mot réchauffe les lieux qui en parlent et refroidit les
// autres ; un calcul reçoit sa réponse, donnée par le vrai interpréteur.

import Link from "next/link";
import { usePathname, useRouter } from "next/navigation";
import { useEffect, useRef, useState, type CSSProperties, type KeyboardEvent, type ReactNode } from "react";
import { CARTE } from "@/lib/carte";
import { executer } from "@/lib/feron";
import { chercher, preparer, type Partie } from "@/lib/recherche";
import "./invite.css";

const IDEES = ["erreur", "3D", "COBOL", "17 * 24", 'longueur("bonjour")'];
const MONTRES = 8;
/** Ce qui ressemble à un calcul : un opérateur après un nombre, un texte ou un appel. */
const CALCUL = /\d\s*[-+*/%<>=]|[("[]/;
/** Le temps de finir un mot avant de calculer. */
const PAUSE = 250;
const LONGUEUR = 120;

const LIEUX = preparer(
  CARTE.flatMap((c) => c.lieux).flatMap(({ href, titre, dit }) => (dit ? [{ href, page: titre, titre, texte: dit }] : [])),
);

let index: Promise<typeof LIEUX> | undefined;
/** Les lieux de la carte, puis toute la documentation. */
const charger = () =>
  (index ??= fetch("/recherche.json")
    .then((r) => (r.ok ? (r.json() as Promise<Partie[]>) : Promise.reject(new Error(String(r.status)))))
    .then((parties) => [...LIEUX, ...preparer(parties)])
    .catch((e) => {
      // La prochaine lettre réessaie.
      index = undefined;
      throw e;
    }));

/** La carte s'ouvre depuis le bouton touché, ou depuis le haut de l'écran au clavier. */
function ouvrir(depuis?: Element) {
  const boite = document.getElementById("invite") as HTMLDialogElement;
  if (boite.open) return;
  const r = depuis?.getBoundingClientRect();
  boite.style.setProperty("--ox", r ? `${r.x + r.width / 2}px` : "50%");
  boite.style.setProperty("--oy", r ? `${r.y + r.height / 2}px` : "0px");
  boite.showModal();
  // Au doigt, le clavier cacherait la carte : il attend qu'on touche la ligne.
  if (matchMedia("(pointer: coarse)").matches) boite.focus();
  else boite.querySelector("input")!.select();
}

export function OuvrirInvite({ className, children }: { className: string; children: ReactNode }) {
  return (
    <button type="button" className={className} aria-haspopup="dialog" onClick={(e) => ouvrir(e.currentTarget)}>
      {children}
    </button>
  );
}

export function Invite() {
  const chemin = usePathname();
  const routeur = useRouter();
  const boite = useRef<HTMLDialogElement>(null);
  const liste = useRef<HTMLUListElement>(null);
  const [demande, setDemande] = useState("");
  const [parties, setParties] = useState(LIEUX);
  const [panne, setPanne] = useState(false);
  const [choisi, setChoisi] = useState(0);
  const [calcul, setCalcul] = useState({ pour: "", texte: "" });
  const [cachee, setCachee] = useState(true);

  useEffect(() => {
    const touche = (e: globalThis.KeyboardEvent) => {
      const ecrit = (e.target as HTMLElement).closest?.("input, textarea, select, [contenteditable]");
      const barre = e.key === "/" && !ecrit && location.pathname.startsWith("/docs");
      if (((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") || barre) {
        e.preventDefault();
        ouvrir();
      }
    };
    addEventListener("keydown", touche);
    return () => removeEventListener("keydown", touche);
  }, []);

  // L'ouverture de l'accueil, les consoles et le pied de page se montrent sans elle.
  useEffect(() => {
    const vus = new Set<Element>();
    const regard = new IntersectionObserver((entrees) => {
      for (const e of entrees) {
        if (e.isIntersecting) vus.add(e.target);
        else vus.delete(e.target);
      }
      setCachee(vus.size > 0);
    });
    document.querySelectorAll(".accueil .hero, .console, .pied").forEach((b) => regard.observe(b));
    return () => regard.disconnect();
  }, [chemin]);

  const question = demande.trim();
  useEffect(() => {
    if (!CALCUL.test(question)) return;
    const attente = setTimeout(() => {
      executer(question).then(
        (r) => {
          const texte = r.erreur ? "" : (r.sortie.trim() || r.valeur || "").replace(/\s+/g, " ");
          const montre = texte.length > LONGUEUR ? `${texte.slice(0, LONGUEUR)}…` : texte;
          setCalcul({ pour: question, texte: texte === question ? "" : montre });
        },
        () => setCalcul({ pour: question, texte: "" }),
      );
    }, PAUSE);
    return () => clearTimeout(attente);
  }, [question]);

  const calcule = calcul.pour === question;
  const reponse = calcule ? calcul.texte : "";
  // Ce qui se calcule ne se cherche pas ; ce qui échoue au calcul se cherche.
  const trouves = reponse || (!calcule && CALCUL.test(question)) ? [] : chercher(parties, demande, MONTRES);
  const chaud = (href: string) => trouves.some((t) => t.href === href || t.href.startsWith(`${href}#`));

  const fermer = () => boite.current?.close();
  const changer = (t: string) => {
    setDemande(t);
    setChoisi(0);
    if (parties === LIEUX)
      charger().then(
        (tout) => {
          setParties(tout);
          setPanne(false);
        },
        () => setPanne(true),
      );
  };
  const aller = (href: string) => {
    fermer();
    // Sur la même page, l'adresse seule change : le navigateur fait défiler.
    if (href.split("#")[0] === location.pathname && href.includes("#")) location.assign(href);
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

  let etat = "Un mot trouve sa page. Un calcul reçoit sa réponse.";
  if (panne && question) etat = "La documentation n'a pas pu être chargée. Vérifiez votre connexion ; la carte reste là.";
  else if (reponse) etat = "Calculé à l'instant par Feron, dans votre navigateur.";
  else if (trouves.length) etat = `${trouves.length} ${trouves.length > 1 ? "passages trouvés" : "passage trouvé"}, les plus proches d'abord.`;
  else if (question && parties !== LIEUX && (calcule || !CALCUL.test(question))) etat = `Rien pour « ${question} ». Essayez un mot plus court, ou un seul mot.`;

  return (
    <>
      <OuvrirInvite className={cachee ? "invite-appel cachee" : "invite-appel"}>
        <b aria-hidden="true">feron&gt;</b>
        <i aria-hidden="true" />
        <span>Où aller ?</span>
        <kbd aria-hidden="true">Ctrl K</kbd>
      </OuvrirInvite>

      <dialog ref={boite} id="invite" className="invite" aria-label="Où aller ?" tabIndex={-1}>
        <div className="invite-ligne">
          <div className="invite-champ">
            <label htmlFor="invite-demande">
              <span className="invisible">Un mot à chercher ou un calcul, </span>feron&gt;
            </label>
            <input
              id="invite-demande"
              type="text"
              role="combobox"
              aria-expanded={trouves.length > 0}
              aria-controls="trouves"
              aria-activedescendant={trouves.length ? `trouve-${choisi}` : undefined}
              aria-autocomplete="list"
              aria-describedby="invite-etat"
              placeholder="Où aller ?"
              maxLength={200}
              autoComplete="off"
              autoCapitalize="off"
              spellCheck={false}
              value={demande}
              onChange={(e) => changer(e.target.value)}
              onKeyDown={clavier}
            />
            {reponse && <output htmlFor="invite-demande">{reponse}</output>}
          </div>
          <button type="button" onClick={fermer}>
            Fermer
          </button>
        </div>
        <div className="invite-aide">
          <p id="invite-etat" role="status">
            {etat}
          </p>
          <div role="group" aria-label="À essayer" data-cherche={question ? "" : undefined}>
            {IDEES.map((m) => (
              <button
                key={m}
                type="button"
                onClick={() => {
                  changer(m);
                  if (!matchMedia("(pointer: coarse)").matches) boite.current?.querySelector("input")?.focus();
                }}
              >
                {m}
              </button>
            ))}
          </div>
        </div>

        <nav className="carte" aria-label="Carte du site" data-cherche={trouves.length ? "" : undefined}>
          {CARTE.map(({ besoin, lieux }, colonne) => (
            <div key={besoin}>
              <h2>{besoin}</h2>
              <ul>
                {lieux.map((l, rang) => (
                  <li key={l.href} style={{ "--i": colonne * 2 + rang } as CSSProperties}>
                    <Link
                      href={l.href}
                      prefetch={false}
                      data-chaud={chaud(l.href) ? "" : undefined}
                      aria-current={l.href === chemin ? "page" : undefined}
                      onClick={fermer}
                    >
                      {l.titre}
                    </Link>
                  </li>
                ))}
              </ul>
            </div>
          ))}
        </nav>

        <ul id="trouves" role="listbox" aria-label="Passages trouvés" ref={liste} hidden={!trouves.length}>
          {trouves.map((r, i) => (
            <li
              key={r.href}
              id={`trouve-${i}`}
              role="option"
              aria-selected={i === choisi}
              onMouseMove={() => i !== choisi && setChoisi(i)}
              onClick={() => aller(r.href)}
            >
              <strong>{r.titre}</strong>
              {r.titre !== r.page && <small>{r.page}</small>}
              <span>{r.extrait.map(([t, vu], k) => (vu ? <mark key={k}>{t}</mark> : t))}</span>
            </li>
          ))}
        </ul>
      </dialog>
    </>
  );
}
