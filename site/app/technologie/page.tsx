import type { Metadata } from "next";
import Link from "next/link";
import { Etat } from "@/components/Etat";
import { AXES, ETATS, type Etat as NomEtat } from "@/lib/technologie";
import "../univers.css";

export const metadata: Metadata = {
  title: "Technologie",
  description:
    "Le moteur de Feron, axe par axe : ce qui fonctionne, ce qui avance, ce qui est à l'étude et ce qui n'est pas prévu.",
};

const SANS_PYTHON = [
  "Tout le langage : fonctions, classes, erreurs, modules",
  "`pourquoi`, `toujours` et `tout ou rien`",
  "Fichiers, JSON, CSV, dates, hasard et maths",
  "La console, `feron verifier`, `feron nouveau` et `feron paquet`",
];
const AVEC_PYTHON = [
  "Les bibliothèques Python, de NumPy à Flask",
  "La fonction `ouvrir`, pour les images et les très grands fichiers",
  "`asynchrone` et `attendre`",
  "Les arguments donnés au programme, lus avec `sys.argv`",
  "Le réseau, tant que Feron n'a pas son module",
];

const code = (texte: string) => texte.split("`").map((m, i) => (i % 2 ? <code key={i}>{m}</code> : m));

export default function Technologie() {
  return (
    <div className="page univers">
      <div className="cadre">
        <h1>Technologie</h1>
        <p className="chapeau">
          Feron exécute vos programmes avec son propre moteur, sans les traduire en Python. Voici ses neuf axes de travail,
          chacun avec son état réel.
        </p>

        <dl className="etats">
          {(Object.keys(ETATS) as NomEtat[]).map((e) => (
            <div key={e}>
              <dt>
                <Etat de={e} />
              </dt>
              <dd>{ETATS[e].sens}</dd>
            </div>
          ))}
        </dl>

        <div className="axes">
          {AXES.map((a) => (
            <section key={a.id} id={a.id}>
              <div className="axe-tete">
                <h2>{a.nom}</h2>
                <Etat de={a.etat} />
              </div>
              <div className="axe-corps">
                <p>{a.present}</p>
                <h3>Ensuite</h3>
                <ul>
                  {a.suite.map((s) => (
                    <li key={s.texte}>
                      <Etat de={s.etat} />
                      <span>{s.texte}</span>
                    </li>
                  ))}
                </ul>
                {a.lien && (
                  <p>
                    <Link href={a.lien.href}>{a.lien.titre}</Link>
                  </p>
                )}
              </div>
            </section>
          ))}
        </div>
      </div>

      <section className="section marine">
        <div className="cadre">
          <div className="intro">
            <h2>Vers l'autonomie.</h2>
            <p>
              Python est un partenaire : il apporte ses bibliothèques, et Feron ne le démarre que si un programme le
              demande. Chaque version doit réduire la colonne de droite.
            </p>
          </div>
          <div className="duo autonomie">
            <div>
              <h3>Feron le fait seul</h3>
              <ul>
                {SANS_PYTHON.map((x) => (
                  <li key={x}>{code(x)}</li>
                ))}
              </ul>
            </div>
            <div>
              <h3>Feron appelle encore Python</h3>
              <ul>
                {AVEC_PYTHON.map((x) => (
                  <li key={x}>{code(x)}</li>
                ))}
              </ul>
            </div>
          </div>
        </div>
      </section>

      <div className="cadre">
        <section className="suite-univers">
          <h2>Voir le moteur travailler.</h2>
          <p>
            L'atelier anime un calcul, du texte au résultat. La feuille de route donne l'ordre des étapes, sans date promise.
          </p>
          <div className="actions">
            <Link className="bouton" href="/atelier">
              Ouvrir l'atelier
            </Link>
            <Link className="bouton contour sur-blanc" href="/docs/feuille-de-route">
              Lire la feuille de route
            </Link>
          </div>
        </section>
      </div>
    </div>
  );
}
