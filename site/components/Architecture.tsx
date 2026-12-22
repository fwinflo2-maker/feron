const RUST = [
  ["Code source", "Un fichier .feron ou la console"],
  ["Lexer", "Découpe le texte en jetons"],
  ["Parser", "Vérifie la grammaire et construit l'arbre"],
  ["Évaluateur", "Parcourt l'arbre et exécute le programme"],
  ["Résultat", "Ce que le programme affiche, ou une erreur"],
];

export function Architecture() {
  return (
    <div className="archi">
      <div className="archi-zone">
        <h3>Feron, écrit en Rust</h3>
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
        Convertit les valeurs, dans les deux sens
      </div>
      <div className="archi-zone python">
        <h3>Python, installé sur l'ordinateur</h3>
        <ol>
          <li>
            <strong>Interpréteur Python</strong>
            Version 3.9 ou plus récente
          </li>
          <li>
            <strong>Bibliothèques</strong>
            NumPy, pandas, Flask et les autres
          </li>
        </ol>
      </div>
    </div>
  );
}
