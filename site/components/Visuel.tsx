// Chaque situation a sa mise en scène, dessinée à partir de la réponse que
// Feron vient de donner. Si la réponse n'a pas la forme attendue, rien ne
// s'affiche : le texte, au-dessus, reste la source.

type Props = { id: string; code: string; sortie: string };

const nombres = (t: string) => (t.match(/-?\d+(?:[.,]\d+)?/g) ?? []).map((n) => Number(n.replace(",", ".")));

/** L'élève : la parabole, et les solutions que Feron a trouvées. */
function Courbe({ code, sortie }: Props) {
  const appel = code.match(/solutions\(\s*(-?\d+),\s*(-?\d+),\s*(-?\d+)\)/);
  const racines = sortie.split("\n")[0]?.match(/\[([^\]]*)\]/)?.[1];
  if (!appel || racines === undefined) return null;
  const [a, b, c] = appel.slice(1).map(Number);
  const zeros = nombres(racines);
  const sommet = -b / (2 * a);
  const large = Math.max(3, ...zeros.map((z) => Math.abs(z - sommet) * 1.45));
  const f = (x: number) => a * x * x + b * x + c;
  const haut = Math.max(Math.abs(f(sommet - large)), Math.abs(f(sommet)));
  const px = (x: number) => 200 + ((x - sommet) / large) * 190;
  const py = (y: number) => 90 - (y / haut) * 78;
  const trace = Array.from({ length: 49 }, (_, i) => sommet - large + (i * large) / 24)
    .map((x, i) => `${i ? "L" : "M"}${px(x).toFixed(1)} ${py(f(x)).toFixed(1)}`)
    .join("");
  // Le cadre serre la courbe, qu'elle soit tournée vers le haut ou vers le bas.
  const bords = [py(f(sommet)), py(f(sommet - large))];
  const cime = Math.min(90, ...bords) - 10;
  const fond = Math.max(90 + 28, ...bords) + 6;
  return (
    <svg viewBox={`0 ${cime} 400 ${fond - cime}`} role="img" aria-label={`Courbe de l'équation, solutions ${zeros.join(" et ") || "aucune"}`}>
      <path className="axe" d={`M0 ${py(0)}H400`} />
      <path className="courbe" key={trace} d={trace} pathLength={1} />
      {zeros.map((z) => (
        <g key={z} transform={`translate(${px(z)} ${py(0)})`}>
          <circle r="7" />
          <text y="24">x = {z}</text>
        </g>
      ))}
    </svg>
  );
}

/** L'enseignant : la liste à chaque passage du tri, en barres. */
function Passages({ sortie }: Props) {
  const lignes = sortie
    .split("\n")
    .map((l) => l.match(/\[([^\]]*)\]/)?.[1])
    .filter((l): l is string => l !== undefined)
    .map(nombres)
    .slice(0, 6);
  if (!lignes.length) return null;
  const max = Math.max(...lignes.flat());
  return (
    <div className="passages" role="img" aria-label="La liste après chaque passage du tri">
      {lignes.map((l, i) => (
        <figure key={i}>
          <div>
            {l.map((v, j) => (
              <i key={j} style={{ height: `${(v / max) * 100}%` }}>
                <b>{v}</b>
              </i>
            ))}
          </div>
          <figcaption>Passage {i + 1}</figcaption>
        </figure>
      ))}
    </div>
  );
}

/** Budget et pannes : des barres horizontales, une par poste. */
function Barres({ sortie, motif, unite }: Props & { motif: RegExp; unite: string }) {
  const postes = sortie
    .split("\n")
    .map((l) => l.match(motif))
    .filter((m): m is RegExpMatchArray => m !== null)
    .map((m) => ({ nom: m[1].trim(), v: Number(m[2]) }));
  if (!postes.length) return null;
  const max = Math.max(...postes.map((p) => p.v));
  return (
    <ul className="barres" aria-label="La réponse, en barres">
      {postes.map((p) => (
        <li key={p.nom}>
          <span>{p.nom}</span>
          <i style={{ "--part": p.v / max } as React.CSSProperties} />
          <b>
            {p.v.toLocaleString("fr-FR")} {unite}
          </b>
        </li>
      ))}
    </ul>
  );
}

/** L'entreprise : chaque commande passée par la règle, et la remise accordée. */
function Regle({ sortie }: Props) {
  const commandes = sortie
    .split("\n")
    .map((l) => l.match(/^\((\d+), (vrai|faux), (\d+)\)\s+(\d+)\s*%/))
    .filter((m): m is RegExpMatchArray => m !== null);
  if (!commandes.length) return null;
  return (
    <ul className="regle-cas" aria-label="Chaque commande et sa remise">
      {commandes.map((m) => (
        <li key={m[0]} data-remise={m[4] === "0" ? "aucune" : undefined}>
          <span>{Number(m[1]).toLocaleString("fr-FR")}</span>
          <small>
            {m[2] === "vrai" ? "client fidèle" : "nouveau client"}
            {m[3] === "0" ? "" : `, ${m[3]} impayés`}
          </small>
          <b>{m[4]} %</b>
        </li>
      ))}
    </ul>
  );
}

export function Visuel(props: Props) {
  switch (props.id) {
    case "eleve":
      return <Courbe {...props} />;
    case "enseignant":
      return <Passages {...props} />;
    case "debutant":
      return <Barres {...props} motif={/^(\S+)\s+(\d+) F/} unite="F" />;
    case "developpeur":
      return <Barres {...props} motif={/^(.+?) : (\d+)$/} unite="pannes" />;
    case "entreprise":
      return <Regle {...props} />;
    default:
      return null;
  }
}
