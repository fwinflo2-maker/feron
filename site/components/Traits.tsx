import { colorer } from "./Code";

// Ce qui distingue Feron, en un index : le trait, sa ligne de code, et l'endroit
// de la page qui le montre en marche.
const TRAITS = [
  { nom: "Programmation en français", texte: "Les mots du langage, les erreurs et la documentation sont en français.", code: 'si note >= 10:\n    afficher("Admis")', vers: "#essayer", voir: "Écrire un programme" },
  { nom: "Traçabilité des calculs", texte: "Demandez d'où vient un montant : le programme répond, ligne par ligne.", code: "net = brut - retenues\npourquoi net", vers: "#instruction-pourquoi", voir: "Voir une explication" },
  { nom: "Règles vérifiables", texte: "Une règle écrite une fois reste vraie, et un contrat s'énonce dans le programme.", code: "toujours total = prix * quantité\nexige total >= 0", vers: "#instruction-toujours", voir: "Voir la règle tenir" },
  { nom: "Fiabilité", texte: "Une opération refusée ne laisse rien à moitié fait.", code: "tout ou rien:\n    stock -= 5", vers: "#instruction-tout-ou-rien", voir: "Voir l'annulation" },
  { nom: "Un moteur en Rust", texte: "Un interpréteur écrit pour Feron, sans bibliothèque externe, qui tourne aussi dans cette page.", code: "lexer.rs → parser.rs\nportee.rs → eval.rs", vers: "#architecture", voir: "Suivre une instruction" },
  { nom: "Ses propres bibliothèques", texte: "Dates, fichiers, réseau et interfaces : des modules en français, compris dans Feron.", code: "importer dates", vers: "/docs/bibliotheque", voir: "Voir les modules" },
];

export function Traits() {
  return (
    <ul className="traits">
      {TRAITS.map((t, i) => (
        <li key={t.nom} data-revele="" style={{ "--i": i } as React.CSSProperties}>
          <a href={t.vers}>
            <h3>{t.nom}</h3>
            <p>{t.texte}</p>
            <pre aria-hidden="true">
              <code>{colorer(t.code, "feron")}</code>
            </pre>
            <span>{t.voir}</span>
          </a>
        </li>
      ))}
    </ul>
  );
}
