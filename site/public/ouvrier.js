// Fil séparé où tourne l'interpréteur : une boucle sans fin n'y fige pas la
// page. Le protocole octet par octet est décrit dans feron/wasm/src/lib.rs.
let module;

/** Exécute un programme Feron, ou traduit un programme Python : `{ python }`. */
async function executer(demande) {
  module ??= fetch("/feron.wasm").then(async (reponse) => {
    if (!reponse.ok) throw new Error(`HTTP ${reponse.status}`);
    return WebAssembly.compile(await reponse.arrayBuffer());
  });
  // Une mémoire neuve à chaque programme : rien ne reste du précédent.
  const { exports: feron } = await WebAssembly.instantiate(await module);
  feron.regler_heure?.(Date.now(), -new Date().getTimezoneOffset());
  feron.vider();
  const python = demande.python;
  for (const octet of new TextEncoder().encode(python ?? demande)) feron.ecrire(octet);
  postMessage({ debut: true });
  const json = new Uint8Array(python === undefined ? feron.executer() : feron.traduire());
  for (let i = 0; i < json.length; i++) json[i] = feron.lire(i);
  return JSON.parse(new TextDecoder().decode(json));
}

onmessage = async ({ data }) => {
  try {
    postMessage({ resultat: await executer(data) });
  } catch (cause) {
    // Pile du navigateur épuisée (RangeError) ou mémoire refusée (RuntimeError).
    const debordement =
      cause instanceof RangeError || /call stack|recursion/i.test(cause.message)
        ? "ses appels, ses formules « toujours » ou ses valeurs sont trop imbriqués pour le navigateur."
        : cause instanceof WebAssembly.RuntimeError
          ? "il demande plus de mémoire que le navigateur n'en accorde."
          : undefined;
    if (!debordement) module = undefined; // un nouvel essai refait le téléchargement
    postMessage(debordement ? { debordement } : { panne: String(cause) });
  }
};
