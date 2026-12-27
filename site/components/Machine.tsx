import Link from "next/link";
import type { CSSProperties } from "react";
import { DEPOT } from "@/lib/site";

// Les modules de l'interpréteur, tels qu'ils sont dans feron/src. Chaque plaque
// est un étage : le programme le traverse de haut en bas.
const ETAGES = [
  { nom: "Lire", texte: "Du texte à un arbre.", modules: [["lexer.rs", "découpe en jetons"], ["parser.rs", "vérifie la grammaire"], ["ast.rs", "l'arbre du programme"]] },
  { nom: "Comprendre", texte: "Avant d'exécuter.", modules: [["portee.rs", "range chaque nom"], ["types.rs", "types facultatifs"], ["verification.rs", "feron verifier"]] },
  { nom: "Exécuter", texte: "Le cœur.", modules: [["eval.rs", "exécute l'arbre"], ["code.rs · machine.rs", "fonctions et boucles, en forme intermédiaire"], ["ramasseur.rs", "libère la mémoire"]] },
  { nom: "Expliquer et outiller", texte: "Autour du programme.", modules: [["raisons.rs", "pourquoi"], ["formatage.rs", "feron formater"], ["serveur.rs · debogueur.rs", "pour les éditeurs"]] },
  { nom: "Le monde", texte: "Seulement si le programme le demande.", modules: [["reseau.rs", "HTTP sans dépendance"], ["parallele.rs", "plusieurs cœurs"], ["python.rs", "les bibliothèques"]] },
];

export function Machine() {
  return (
    <div className="machine">
      <ol className="pile">
        {ETAGES.map((e, i) => (
          <li key={e.nom} className="plaque" data-revele="" style={{ "--i": i } as CSSProperties}>
            <div className="plaque-nom">
              <h3>{e.nom}</h3>
              <p>{e.texte}</p>
            </div>
            <ul>
              {e.modules.map(([fichier, role]) => (
                <li key={fichier}>
                  <code>{fichier}</code>
                  <span>{role}</span>
                </li>
              ))}
            </ul>
          </li>
        ))}
      </ol>
      <p className="suite-liens">
        <Link href="/docs/architecture">Lire l'architecture</Link>
        <a href={`${DEPOT}/tree/main/feron/src`}>Ouvrir le code du moteur</a>
      </p>
    </div>
  );
}
