import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Etat } from "@/components/Etat";
import { cellule } from "../docs/_tableau";
import { DEPOT, DOCS } from "@/lib/site";
import { ETAPES, OUTILS } from "@/lib/technologie";
import "../univers.css";

export const metadata: Metadata = {
  title: "Construire",
  description:
    "Créer, vérifier et partager un projet Feron ; l'état réel des outils et l'ordre dans lequel les suivants arrivent.",
};

const GESTES = [
  {
    titre: "Créer",
    texte: "Un dossier prêt à l'emploi, avec un premier programme.",
    commande: "feron nouveau boutique\ncd boutique\nferon principal.fe",
    lien: { href: "/docs/projets", titre: "Créer un projet" },
  },
  {
    titre: "Équiper",
    texte: "Une bibliothèque externe ou un paquet écrit en Feron, rangés dans le projet.",
    commande: "feron installer pandas\nferon paquet ajouter ../conversions",
    lien: { href: "/docs/paquets", titre: "Partager un paquet" },
  },
  {
    titre: "Vérifier",
    texte: "Les erreurs de tout le dossier, sans rien exécuter.",
    commande: "feron verifier",
    lien: { href: "/docs/commandes", titre: "Toutes les commandes" },
  },
];

export default function Construire() {
  const guides = DOCS.filter((d) => d.groupe === "Guides pratiques");
  return (
    <div className="page univers">
      <div className="cadre">
        <h1>Construire</h1>
        <p className="chapeau">
          Une seule commande, <code>feron</code>, accompagne un projet de sa création à son partage. Cette page montre ce
          qu'elle fait aujourd'hui et les outils qui manquent encore.
        </p>
        <div className="actions">
          <Link className="bouton" href="/telecharger">
            Installer Feron
          </Link>
          <Link className="bouton contour sur-blanc" href="/docs/premier-projet">
            Suivre un premier projet
          </Link>
        </div>

        <div className="gestes">
          {GESTES.map((g) => (
            <section key={g.titre}>
              <h2>{g.titre}</h2>
              <p>{g.texte}</p>
              <Code langue="texte">{g.commande}</Code>
              <p>
                <Link href={g.lien.href}>{g.lien.titre}</Link>
              </p>
            </section>
          ))}
        </div>

        <section className="suite-univers">
          <h2>Partir d'un besoin.</h2>
          <ul className="portes-liens">
            {guides.map((g) => (
              <li key={g.href}>
                <Link href={g.href}>{g.titre}</Link>
              </li>
            ))}
          </ul>
        </section>

        <section className="suite-univers" id="outils">
          <h2>L'état des outils.</h2>
          <p>Programmer tous les jours demande plus qu'un langage. Voici ce qui est publié, ce qui s'écrit et ce qui manque.</p>
          <div className="tableau outils" tabIndex={0} role="region" aria-label="Les outils de Feron">
            <table>
              <thead>
                <tr>
                  <th scope="col">Outil</th>
                  <th scope="col">État</th>
                  <th scope="col">Aujourd'hui</th>
                </tr>
              </thead>
              <tbody>
                {OUTILS.map((o) => (
                  <tr key={o.nom}>
                    <th scope="row">{o.nom}</th>
                    <td>
                      <Etat de={o.etat} />
                    </td>
                    <td>{cellule(o.present)}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>

        <section className="suite-univers">
          <h2>Dans quel ordre, et pourquoi.</h2>
          <p>
            D'abord ce qui sert chaque jour, puis ce qui demandait le plus de travail. Chaque étape a un critère, vérifié à
            chaque changement de Feron. La suite est de les faire employer par d'autres que leur auteur.
          </p>
          <ol className="etapes-outils">
            {ETAPES.map((e) => (
              <li key={e.nom}>
                <div>
                  <h3>{e.nom}</h3>
                  <Etat de={e.etat} />
                </div>
                <div>
                  <p>{cellule(e.contenu)}</p>
                  <p className="etape-raison">{cellule(e.raison)}</p>
                </div>
                <p className="etape-critere">
                  <strong>Réussi quand</strong>
                  {cellule(e.critere)}
                </p>
              </li>
            ))}
          </ol>
        </section>

        <section className="suite-univers">
          <h2>Construire Feron lui-même.</h2>
          <p>
            Le code du langage, de ses tests et de ce site est public. Une étape vous intéresse ? Dites-le dans un ticket
            avant de commencer, pour éviter de travailler à deux sur la même.
          </p>
          <div className="actions">
            <a className="bouton contour sur-blanc" href={DEPOT}>
              Ouvrir le dépôt
            </a>
            <a className="bouton contour sur-blanc" href={`${DEPOT}/issues`}>
              Proposer une contribution
            </a>
          </div>
        </section>
      </div>
    </div>
  );
}
