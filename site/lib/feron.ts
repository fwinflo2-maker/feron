// Charge l'interpréteur Feron (Rust compilé en WebAssembly) et l'appelle.
// Le protocole octet par octet est décrit dans feron/wasm/src/lib.rs.

export type Arbre = { l: string; e: Arbre[] };
export type Jeton = { f: string; t: string };
export type Resultat = {
  jetons?: Jeton[];
  arbres?: Arbre[];
  sortie: string;
  valeur?: string;
  type?: string;
  erreur?: { genre: string; message: string; aide?: string; ligne: number; colonne: number; rendu: string };
};

export type Module = {
  /** Heure de la page : millisecondes depuis 1970, et décalage local en minutes. */
  regler_heure(ms: number, decalage: number): void;
  vider(): void;
  ecrire(octet: number): void;
  executer(): number;
  lire(position: number): number;
};

/** Ce que rend la traduction d'un programme Python ; sans `texte`, il est illisible. */
export type Traduit = { texte?: string; remarques: { ligne: number; bloquante: boolean; message: string }[] };

/** Un appel complet : le texte entre, le JSON de l'interpréteur sort. */
export function interpreter(feron: Module, source: string): Resultat {
  feron.regler_heure(Date.now(), -new Date().getTimezoneOffset());
  feron.vider();
  for (const octet of new TextEncoder().encode(source)) feron.ecrire(octet);
  const json = new Uint8Array(feron.executer());
  for (let i = 0; i < json.length; i++) json[i] = feron.lire(i);
  return JSON.parse(new TextDecoder().decode(json));
}

const DUREE_MAX = 10_000;
const NBSP = "\u00a0";

let ouvrier: Worker | undefined;
let file: Promise<unknown> = Promise.resolve();

function arret(message: string): Resultat {
  const erreur = { genre: "Programme interrompu", message, ligne: 1, colonne: 1 };
  return { sortie: "", erreur: { ...erreur, rendu: `${erreur.genre}${NBSP}: ${message}` } };
}

/** Confie le programme au fil séparé, et l'arrête s'il dure trop longtemps. */
function confier(demande: string | { python: string }): Promise<Resultat> {
  return new Promise((resoudre, rejeter) => {
    const fil = (ouvrier ??= new Worker("/ouvrier.js"));
    let minuteur: ReturnType<typeof setTimeout> | undefined;
    const finir = (garder: boolean) => {
      clearTimeout(minuteur);
      if (garder) return;
      fil.terminate();
      ouvrier = undefined;
    };
    fil.onmessage = ({ data }) => {
      if (data.debut) {
        // Le téléchargement du module ne compte pas dans la durée.
        minuteur = setTimeout(() => {
          finir(false);
          resoudre(arret("il n'a pas fini en dix secondes. Vérifiez que chaque boucle s'arrête."));
        }, DUREE_MAX);
        return;
      }
      finir(!data.debordement);
      if (data.resultat) resoudre(data.resultat);
      else if (data.debordement) resoudre(arret(data.debordement));
      else rejeter(new Error(data.panne));
    };
    fil.onerror = () => {
      finir(false);
      rejeter(new Error("fil d'exécution indisponible"));
    };
    fil.postMessage(demande);
  });
}

function attendre(demande: string | { python: string }): Promise<Resultat> {
  const suite = file.then(() => confier(demande));
  file = suite.catch(() => undefined);
  return suite;
}

/** Exécute un programme dans le navigateur, l'un après l'autre. */
export const executer = (source: string): Promise<Resultat> => attendre(source);

/** Traduit un programme Python en Feron, dans le navigateur lui aussi. */
export async function traduire(python: string): Promise<Traduit> {
  const recu = (await attendre({ python })) as Resultat | Traduit;
  if ("remarques" in recu) return recu;
  return { remarques: [{ ligne: 1, bloquante: true, message: recu.erreur?.message ?? "traduction interrompue" }] };
}
