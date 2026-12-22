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
  vider(): void;
  ecrire(octet: number): void;
  executer(): number;
  lire(position: number): number;
};

let chargement: Promise<Module> | undefined;

function charger(): Promise<Module> {
  chargement ??= fetch("/feron.wasm")
    .then((reponse) => {
      if (!reponse.ok) throw new Error(`HTTP ${reponse.status}`);
      return reponse.arrayBuffer();
    })
    .then((octets) => WebAssembly.instantiate(octets))
    .then(({ instance }) => instance.exports as unknown as Module)
    .catch((cause) => {
      chargement = undefined; // un nouvel essai refait le téléchargement
      throw cause;
    });
  return chargement;
}

/** Un appel complet : le texte entre, le JSON de l'interpréteur sort. */
export function interpreter(feron: Module, source: string): Resultat {
  feron.vider();
  for (const octet of new TextEncoder().encode(source)) feron.ecrire(octet);
  const json = new Uint8Array(feron.executer());
  for (let i = 0; i < json.length; i++) json[i] = feron.lire(i);
  return JSON.parse(new TextDecoder().decode(json));
}

export async function executer(source: string): Promise<Resultat> {
  return interpreter(await charger(), source);
}
