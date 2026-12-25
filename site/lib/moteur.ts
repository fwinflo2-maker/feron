// Le trajet d'une instruction, préparé pendant la construction du site. Jetons,
// arbre et valeurs viennent de l'interpréteur, par le même plan que l'atelier.
import type { Resultat } from "./feron";
import { construirePlan } from "./plan";

export type Mot = { texte: string; famille: string; /** Place dans le texte, en caractères. */ place: number; /** Son nœud dans l'arbre ; rien pour une parenthèse. */ noeud: number | null };
export type Point = { x: number; y: number; parent: number | null; /** Étape de calcul où il disparaît dans son parent. */ fond?: number };
export type Calcul = { noeud: number; valeur: string; phrase: string };
export type Trajet = { source: string; nom: string; mots: Mot[]; points: Point[]; calculs: Calcul[]; valeur: string; type: string };

type Executer = (source: string) => Promise<Resultat>;

export async function tracer(source: string, executer: Executer): Promise<Trajet> {
  const [nom, expression] = source.split(/ = (.*)/s);
  const plan = await construirePlan(expression, executer);
  const total = await executer(source);
  const fin = await executer(`${source}\n${nom}`);
  if (total.erreur || plan.etapes.some((e) => e.genre === "erreur")) throw new Error(`« ${source} » ne se trace pas`);

  // Le nœud 0 est « = » ; 1 est le nom ; l'expression suit.
  const decale = (id: number) => id + 2;
  const enfants = new Map<number, number[]>([[0, [1, 2]], [1, []], ...plan.noeuds.map((n, i): [number, number[]] => [decale(i), n.enfants.map(decale)])]);
  const parents = [null, 0, ...plan.noeuds.map((n) => (n.parent === null ? 0 : decale(n.parent)))];
  const points: Point[] = parents.map((parent) => ({ x: 0, y: 0, parent }));
  let feuille = 0;
  let fond = 0;
  (function poser(id: number, prof: number): number {
    fond = Math.max(fond, prof);
    const xs = enfants.get(id)!.map((e) => poser(e, prof + 1));
    points[id].y = prof;
    return (points[id].x = xs.length ? (Math.min(...xs) + Math.max(...xs)) / 2 : feuille++);
  })(0, 0);
  for (const p of points) {
    p.x = (p.x + 0.5) / feuille;
    p.y = (p.y + 0.5) / (fond + 1);
  }

  const calculs = plan.etapes
    .filter((e) => e.genre === "calcul")
    .map((e) => ({ noeud: decale(e.noeud!), valeur: e.valeur!, phrase: e.titre.replace("L'évaluateur calcule ", "") }));
  calculs.forEach((c, i) => {
    const descendre = (id: number) =>
      enfants.get(id)!.forEach((e) => {
        points[e].fond ??= i;
        descendre(e);
      });
    descendre(c.noeud);
  });

  const mots: Mot[] = [];
  let depuis = 0;
  const pieces = plan.pieces.map((p) => ({ texte: p.texte, famille: p.famille, noeud: p.noeud === null || !p.premiere ? null : decale(p.noeud) }));
  for (const p of [{ texte: nom, famille: "nom", noeud: 1 }, { texte: "=", famille: "symbole", noeud: 0 }, ...pieces]) {
    const place = source.indexOf(p.texte, depuis);
    if (place < 0) throw new Error(`« ${p.texte} » est introuvable dans « ${source} »`);
    depuis = place + p.texte.length;
    mots.push({ ...p, place });
  }
  return { source, nom, mots, points, calculs, valeur: fin.valeur ?? "", type: fin.type ?? "" };
}
