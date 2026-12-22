const RUST = [
  ["Code source", "Un fichier .feron ou la console"],
  ["Lexer", "Découpe le texte en jetons"],
  ["Parser", "Vérifie la grammaire"],
  ["Arbre", "Représente le programme"],
  ["Évaluateur", "Exécute et répond"],
];

export function Architecture() {
  return (
    <div className="archi">
      <div className="archi-zone">
        <h3>Côté Rust, disponible</h3>
        <ol>
          {RUST.map(([nom, role]) => (
            <li key={nom}>
              <strong>{nom}</strong>
              {role}
            </li>
          ))}
        </ol>
      </div>
      <div className="archi-pont">
        <strong>Pont PyO3</strong>
        Convertit les types, dans les deux sens
      </div>
      <div className="archi-zone prevue">
        <h3>Côté Python, prévu en phase 3</h3>
        <ol>
          <li>
            <strong>CPython embarqué</strong>
            Exécute le code Python
          </li>
          <li>
            <strong>Bibliothèques</strong>
            NumPy en priorité
          </li>
        </ol>
      </div>
    </div>
  );
}
