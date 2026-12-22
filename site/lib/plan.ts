// Prépare l'animation d'une expression : ses jetons, son arbre, puis chaque
// calcul dans l'ordre où l'évaluateur le fait. Toutes les valeurs viennent de
// l'interpréteur, appelé sur chaque sous-expression.
import type { Arbre, Resultat } from "./feron";

export type Piece = { texte: string; famille: string; noeud: number | null; premiere: boolean };
export type Noeud = { label: string; enfants: number[]; parent: number | null; prof: number };
export type Etape = {
  genre: "source" | "jetons" | "arbre" | "calcul" | "resultat" | "erreur";
  titre: string;
  texte: string;
  noeud?: number;
  valeur?: string;
  /** Nœuds que l'évaluateur n'a pas eu besoin de calculer. */
  sautes?: number[];
};
export type Plan = { source: string; pieces: Piece[]; noeuds: Noeud[]; etapes: Etape[]; rendu?: string };

type Executer = (source: string) => Promise<Resultat>;

const majuscule = (t: string) => t.charAt(0).toUpperCase() + t.slice(1);
const PONCTUATION = new Set(["(", ")", ","]);
/** Instructions, collections et méthodes : l'animation ne les montre pas. */
const COMPLEXES =
  /^(=|si|sinon.*|alors|tant que|pour|fonction .*|retourner|essayer|liste|tuple|dictionnaire|appel|dans( .*)?|\[.*\]|\..+)$/;
const estAppel = (n: Noeud) => n.label.endsWith("()");
const estPonctuation = (p: Piece) => p.famille === "symbole" && PONCTUATION.has(p.texte);

export async function construirePlan(source: string, executer: Executer): Promise<Plan> {
  const total = await executer(source);
  const pieces: Piece[] = (total.jetons ?? [{ f: "texte", t: source }])
    .filter((j) => j.f !== "structure")
    .map((j) => ({ texte: j.t, famille: j.f, noeud: null, premiere: true }));
  const noeuds: Noeud[] = [];
  const etapes: Etape[] = [
    { genre: "source", titre: "Vous écrivez", texte: "Pour l'ordinateur, ce n'est encore qu'une suite de caractères." },
  ];
  const plan: Plan = { source, pieces, noeuds, etapes, rendu: total.erreur?.rendu };
  const echec = (noeud?: number) =>
    etapes.push({
      genre: "erreur",
      titre: total.erreur?.genre ?? "Erreur",
      texte: `${majuscule(total.erreur?.message ?? "Écrivez une expression à calculer")}.`,
      noeud,
    });

  if (total.jetons)
    etapes.push({
      genre: "jetons",
      titre: "Le texte est découpé",
      texte: "Les caractères se regroupent en jetons. Chacun reçoit une famille : nombre, symbole, mot-clé.",
    });
  if (!total.arbres?.length) {
    echec();
    return plan;
  }
  const simple = (a: Arbre): boolean => !COMPLEXES.test(a.l) && a.e.every(simple);
  if (total.arbres.length > 1 || !total.arbres.every(simple)) {
    etapes.push({
      genre: "erreur",
      titre: "Une expression à la fois",
      texte: "L'atelier anime une seule expression de calcul. Pour un programme complet, utilisez la console.",
    });
    plan.rendu = undefined;
    return plan;
  }

  (function numeroter(a: Arbre, parent: number | null, prof: number): number {
    const id = noeuds.length;
    noeuds.push({ label: a.l, enfants: [], parent, prof });
    for (const e of a.e) noeuds[id].enfants.push(numeroter(e, id, prof + 1));
    return id;
  })(total.arbres[0], null, 0);

  // Chaque jeton rejoint son nœud : on relit l'arbre dans l'ordre du texte.
  const ordre: number[] = [];
  (function lire(id: number) {
    const { enfants } = noeuds[id];
    if (estAppel(noeuds[id]) || enfants.length < 2) {
      ordre.push(id);
      enfants.forEach(lire);
    } else {
      enfants.forEach((e, i) => {
        if (i > 0) ordre.push(id);
        lire(e);
      });
    }
  })(0);
  const vus = new Set<number>();
  let rang = 0;
  for (const p of pieces) {
    if (estPonctuation(p)) continue;
    const id = ordre[rang++];
    if (id === undefined) break;
    p.noeud = id;
    p.premiere = !vus.has(id);
    vus.add(id);
  }

  etapes.push({
    genre: "arbre",
    titre: "L'arbre est construit",
    texte: noeuds.length === 1
      ? "Un seul jeton porte une valeur : l'arbre n'a qu'un nœud."
      : pieces.some((p) => p.famille === "symbole" && p.texte === "(") && !noeuds.some(estAppel)
        ? "Les jetons s'organisent en arbre. Les parenthèses ont donné l'ordre des calculs : elles peuvent disparaître."
        : "Les jetons s'organisent en arbre. Ce qui est en bas se calcule en premier.",
  });

  const ecrire = (id: number, jusque = Infinity): string => {
    const { label, enfants } = noeuds[id];
    if (estAppel(noeuds[id])) return `${label.slice(0, -2)}(${enfants.map((e) => ecrire(e)).join(", ")})`;
    if (enfants.length === 0) return label;
    if (enfants.length === 1) return `(${label} ${ecrire(enfants[0])})`;
    const signes = enfants.length === 2 ? [label] : label.split(" ");
    const suite = enfants.slice(0, jusque).map((e, i) => (i ? `${signes[i - 1]} ` : "") + ecrire(e));
    return `(${suite.join(" ")})`;
  };
  const valeurs = new Map<number, string>();
  const lireValeur = (id: number) => valeurs.get(id) ?? noeuds[id].label;
  const sousArbre = (id: number): number[] => [id, ...noeuds[id].enfants.flatMap(sousArbre)];

  /** La réponse est-elle déjà connue avant de calculer l'enfant de rang i ? */
  async function connue(id: number, i: number): Promise<boolean> {
    const { label, enfants } = noeuds[id];
    if (i === 1 && (label === "et" || label === "ou")) {
      const inverse = (await executer(`non ${ecrire(enfants[0])}`)).valeur;
      return inverse === (label === "et" ? "vrai" : "faux");
    }
    if (i > 1 && !estAppel(noeuds[id])) return (await executer(ecrire(id, i))).valeur === "faux";
    return false;
  }

  async function calculer(id: number): Promise<boolean> {
    const n = noeuds[id];
    if (n.enfants.length === 0 && !estAppel(n)) return true;
    let faits = n.enfants;
    for (const [i, e] of n.enfants.entries()) {
      if (await connue(id, i)) {
        faits = n.enfants.slice(0, i);
        break;
      }
      if (!(await calculer(e))) return false;
    }
    const r = await executer(ecrire(id));
    if (r.erreur) {
      echec(id);
      return false;
    }
    const valeur = r.valeur ?? "rien";
    const signes = n.enfants.length > 2 ? n.label.split(" ") : [n.label];
    const sautes = n.enfants.slice(faits.length).flatMap(sousArbre);
    const operation = estAppel(n)
      ? `${n.label.slice(0, -2)}(${n.enfants.map(lireValeur).join(", ")})`
      : n.enfants.length === 1
        ? `${n.label} ${lireValeur(n.enfants[0])}`
        : faits.map((e, i) => (i ? `${signes[i - 1]} ` : "") + lireValeur(e)).join(" ");
    let titre = `L'évaluateur calcule ${operation}`;
    let texte = estAppel(n)
      ? n.label === "afficher()"
        ? "La fonction reçoit ses valeurs, déjà calculées, et les affiche."
        : `La fonction reçoit ses valeurs, déjà calculées, et donne ${valeur}.`
      : `La réponse, ${valeur}, prend la place de l'opération dans l'arbre.`;
    if (sautes.length) {
      titre = "L'évaluateur s'arrête là";
      texte =
        faits.length > 1
          ? `${operation} est déjà faux. La suite n'est jamais calculée.`
          : `Avec «\u00a0${n.label}\u00a0», ${operation} à gauche suffit pour répondre. La suite n'est jamais calculée.`;
    }
    valeurs.set(id, valeur);
    etapes.push({ genre: "calcul", titre, texte, noeud: id, valeur, sautes });
    return true;
  }

  if (await calculer(0)) {
    const affiche = total.sortie.trimEnd();
    etapes.push({
      genre: "resultat",
      titre: "Feron répond",
      texte: affiche ? "Le texte s'affiche à l'écran." : total.type ? `Un résultat de type ${total.type}.` : "L'expression ne vaut rien.",
      noeud: 0,
      valeur: affiche || total.valeur || "rien",
    });
  }
  return plan;
}
