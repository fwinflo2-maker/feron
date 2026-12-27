"use client";

import Link from "next/link";
import { useEffect, useRef, useState } from "react";
import { executer } from "@/lib/feron";
import { colorer } from "./Code";

// L'établi, au pied du F : un programme s'écrit, puis le vrai interpréteur
// l'exécute dans le navigateur. Le résultat de départ vient du même
// interpréteur, appelé pendant la construction du site.

export type Ouvrage = { nom: string; code: string; sortie: string; jetons: number; arbres: number };

// Les étapes réelles de l'interpréteur ; les deux comptes viennent de lui.
const CHAINE = (jetons: number, arbres: number) => [
  { nom: "Code", detail: "essai.fe" },
  { nom: "Jetons", detail: `${jetons} trouvés`, fichier: "lexer.rs" },
  { nom: "Arbre", detail: `${arbres} instruction${arbres > 1 ? "s" : ""}`, fichier: "parser.rs" },
  { nom: "Portée", detail: "noms rangés", fichier: "portee.rs" },
  { nom: "Exécution", detail: "noyau Rust", fichier: "eval.rs" },
  { nom: "Réponse", detail: "ci-dessous" },
];

const PAR_CARACTERE = 26;
// L'aile du F a fini de s'assembler à ce moment, compté depuis l'arrivée sur la page.
const AILE_PRETE = 2600;
const pause = (ms: number) => new Promise((suite) => setTimeout(suite, ms));

export function Etabli({ ouvrages }: { ouvrages: Ouvrage[] }) {
  const [choix, setChoix] = useState(0);
  const [lu, setLu] = useState(ouvrages[0].code.length);
  const [etat, setEtat] = useState<"attente" | "ecriture" | "execution" | "fini">("attente");
  const [sortie, setSortie] = useState(ouvrages[0].sortie);
  const [compte, setCompte] = useState({ jetons: ouvrages[0].jetons, arbres: ouvrages[0].arbres });
  const [annonce, setAnnonce] = useState("");
  const bloc = useRef<HTMLDivElement>(null);
  const reponse = useRef<HTMLDivElement>(null);
  const numero = useRef(0);
  const { code } = ouvrages[choix];
  // Après la réponse, chaque ligne citée par Feron s'éclaire dans le programme.
  const [citee, setCitee] = useState<number | null>(null);
  const lignes = sortie.split("\n");
  const source = (i: number | null) => (i === null ? undefined : Number(lignes[i]?.match(/, ligne (\d+)/)?.[1]) || undefined);

  useEffect(() => {
    setCitee(null);
    if (etat !== "fini" || source(0) === undefined || window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    let i = -1;
    const pas = setInterval(() => {
      i++;
      setCitee(i < lignes.length ? i : null);
      if (i >= lignes.length) clearInterval(pas);
    }, 850);
    return () => clearInterval(pas);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [etat, sortie]);

  /** Le vrai interpréteur répond, et l'aile du F s'embrase. */
  async function lancer(i: number, demande: boolean) {
    const n = ++numero.current;
    setChoix(i);
    setLu(ouvrages[i].code.length);
    setEtat("execution");
    const r = reponse.current?.getBoundingClientRect();
    if (r) window.dispatchEvent(new CustomEvent("feron:execution", { detail: { x: r.x + r.width / 2, y: r.y } }));
    let texte = ouvrages[i].sortie;
    let mesure = { jetons: ouvrages[i].jetons, arbres: ouvrages[i].arbres };
    try {
      const [resultat] = await Promise.all([executer(ouvrages[i].code), pause(480)]);
      if (!resultat.erreur) {
        texte = resultat.sortie.trimEnd();
        mesure = {
          jetons: resultat.jetons?.filter((j) => j.f !== "structure").length ?? mesure.jetons,
          arbres: resultat.arbres?.length ?? mesure.arbres,
        };
      }
    } catch {
      // Module indisponible : reste la réponse obtenue à la construction.
    }
    if (n !== numero.current) return;
    setSortie(texte);
    setCompte(mesure);
    setEtat("fini");
    if (demande) setAnnonce(`Feron répond : ${texte}`);
  }

  /** Le programme s'écrit caractère par caractère, puis s'exécute. */
  function ecrire(i: number, demande: boolean) {
    const n = ++numero.current;
    const total = ouvrages[i].code.length;
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return void lancer(i, demande);
    setChoix(i);
    setLu(0);
    setEtat("ecriture");
    const debut = performance.now();
    const avancer = (t: number) => {
      if (n !== numero.current) return;
      const fait = Math.min(total, Math.max(0, Math.floor((t - debut) / PAR_CARACTERE)));
      setLu(fait);
      if (fait < total) requestAnimationFrame(avancer);
      else void lancer(i, demande);
    };
    requestAnimationFrame(avancer);
  }

  // La première écriture attend que l'établi soit visible et l'aile assemblée.
  useEffect(() => {
    let attente: ReturnType<typeof setTimeout>;
    const regard = new IntersectionObserver(
      ([e]) => {
        if (!e.isIntersecting) return;
        regard.disconnect();
        attente = setTimeout(() => ecrire(0, false), Math.max(300, AILE_PRETE - performance.now()));
      },
      { threshold: 0.4 },
    );
    regard.observe(bloc.current!);
    const suivi = numero;
    return () => {
      regard.disconnect();
      clearTimeout(attente);
      suivi.current++;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  return (
    <div className="etabli" data-etat={etat} ref={bloc} role="region" aria-label="Un programme Feron qui s'exécute">
      <ol className="chaine" aria-label="Le trajet du programme dans Feron">
        {CHAINE(compte.jetons, compte.arbres).map((e, i) => (
          <li key={e.nom} style={{ "--i": i } as React.CSSProperties} data-rust={e.fichier ? "" : undefined}>
            <strong>{e.nom}</strong>
            <small>{e.detail}</small>
            {e.fichier && <code>{e.fichier}</code>}
          </li>
        ))}
      </ol>
      <div className="large etabli-in">
        <div className="etabli-programme">
          <div className="exemples" role="group" aria-label="Choisir un programme">
            {ouvrages.map((o, i) => (
              <button key={o.nom} type="button" aria-pressed={i === choix} onClick={() => ecrire(i, true)}>
                {o.nom}
              </button>
            ))}
          </div>
          <pre tabIndex={0} role="group" aria-label={`Programme : ${code}`}>
            <code aria-hidden="true">
              {etat === "fini" ? (
                code.split("\n").map((ligne, i) => (
                  <span key={i} className="citable" data-vive={source(citee) === i + 1 || undefined}>
                    {colorer(ligne, "feron")}
                    {"\n"}
                  </span>
                ))
              ) : (
                <>
                  {colorer(code.slice(0, lu), "feron")}
                  {etat === "ecriture" && <i className="curseur" />}
                  <span className="a-venir">{code.slice(lu)}</span>
                </>
              )}
            </code>
          </pre>
        </div>
        <div className="etabli-reponse" ref={reponse}>
          <div className="etabli-barre">
            <strong>{etat === "execution" ? "Feron exécute" : "Feron répond"}</strong>
            <button type="button" className="executer" onClick={() => void lancer(choix, true)}>
              Exécuter
            </button>
          </div>
          <pre key={`${choix}-${etat === "fini"}`} tabIndex={0} role="group" aria-label="Réponse de Feron">
            {(etat === "fini" || etat === "attente") &&
              lignes.map((ligne, i) => (
                <span
                  key={i}
                  style={{ "--rang": i } as React.CSSProperties}
                  data-vive={citee === i || undefined}
                  onPointerEnter={() => setCitee(i)}
                  onPointerLeave={() => setCitee(null)}
                >
                  {ligne}
                  {"\n"}
                </span>
              ))}
          </pre>
          <Link href={`/console#code=${encodeURIComponent(code)}`}>Modifier ce programme</Link>
        </div>
      </div>
      <p className="invisible" aria-live="polite">
        {annonce}
      </p>
    </div>
  );
}
