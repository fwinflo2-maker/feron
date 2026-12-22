"use client";

import { useEffect, useRef, useState, type CSSProperties } from "react";
import { colorer } from "./Code";

// Un programme Python qui devient du Feron, mot à mot. Une paire [python, feron]
// marque chaque mot qui change ; le reste du code ne bouge pas, il se décale.
type Morceau = string | [string, string];

const PROGRAMMES: { nom: string; lignes: Morceau[][] }[] = [
  {
    nom: "Fonction",
    lignes: [
      [["def", "fonction"], " factorielle(n):"],
      ["    ", ["if", "si"], " n <= 1:"],
      ["        ", ["return", "retourner"], " 1"],
      ["    ", ["else", "sinon"], ":"],
      ["        ", ["return", "retourner"], " n * factorielle(n - 1)"],
      [""],
      [["print", "afficher"], "(factorielle(5))"],
    ],
  },
  {
    nom: "Boucle",
    lignes: [
      ["total = 0"],
      [["for", "pour"], " note ", ["in", "dans"], " [12, 15, 9]:"],
      ["    ", ["if", "si"], " note >= 10 ", ["and", "et"], " ", ["not", "non"], " total > 50:"],
      ["        total = total + note"],
      ["    ", ["elif", "sinon si"], " note == 0:"],
      ["        ", ["break", "arrêter"]],
      [["print", "afficher"], '("Total :", total)'],
    ],
  },
  {
    nom: "Erreurs",
    lignes: [
      [["def", "fonction"], " diviser(a, b):"],
      ["    ", ["try", "essayer"], ":"],
      ["        ", ["return", "retourner"], " a / b"],
      ["    ", ["except", "sauf"], ":"],
      ["        ", ["return", "retourner"], " ", ["None", "rien"]],
      [""],
      [["print", "afficher"], "(diviser(1, 0))"],
    ],
  },
  {
    nom: "NumPy",
    lignes: [
      [["import", "importer"], " numpy ", ["as", "comme"], " np"],
      [""],
      ["notes = np.array([12, 15, 9])"],
      [["while", "tant que"], " np.mean(notes) < 13:"],
      ["    notes = notes + 1"],
      [""],
      [["print", "afficher"], "(np.mean(notes))"],
    ],
  },
];

export function Traduction() {
  const [choix, setChoix] = useState(0);
  const [feron, setFeron] = useState(false);
  const cadre = useRef<HTMLDivElement>(null);
  const { lignes } = PROGRAMMES[choix];

  // La première traduction se joue quand le programme entre à l'écran.
  useEffect(() => {
    let attente: ReturnType<typeof setTimeout>;
    const regard = new IntersectionObserver(
      ([e]) => {
        if (!e.isIntersecting) return;
        regard.disconnect();
        attente = setTimeout(() => setFeron(true), 900);
      },
      { threshold: 0.6 },
    );
    regard.observe(cadre.current!);
    return () => {
      regard.disconnect();
      clearTimeout(attente);
    };
  }, []);

  let rang = 0;
  return (
    <div className="traduction" ref={cadre}>
      <div className="traduction-tete">
        <div className="exemples" role="group" aria-label="Programme à traduire">
          {PROGRAMMES.map((p, i) => (
            <button key={p.nom} type="button" aria-pressed={i === choix} onClick={() => setChoix(i)}>
              {p.nom}
            </button>
          ))}
        </div>
        <div className="bascule" role="group" aria-label="Langage affiché" data-feron={feron}>
          <button type="button" aria-pressed={!feron} onClick={() => setFeron(false)}>
            Python
          </button>
          <button type="button" aria-pressed={feron} onClick={() => setFeron(true)}>
            Feron
          </button>
        </div>
      </div>
      <pre tabIndex={0} key={choix}>
        <code>
          {lignes.map((ligne, i) => (
            <span className="ligne" key={i}>
              {ligne.map((m, j) => {
                if (typeof m === "string") return <span key={j}>{colorer(m, "feron")}</span>;
                const style = {
                  width: `${m[feron ? 1 : 0].length}ch`,
                  "--rang": rang++,
                } as CSSProperties;
                const classe = m[0] === "print" ? "mot c-fon" : "mot c-mot";
                return (
                  <span key={j} className={classe} data-feron={feron} style={style}>
                    <span aria-hidden={feron}>{m[0]}</span>
                    <span aria-hidden={!feron}>{m[1]}</span>
                  </span>
                );
              })}
              {"\n"}
            </span>
          ))}
        </code>
      </pre>
    </div>
  );
}
