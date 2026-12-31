// Hôte JavaScript de Feron : charge des modules npm ou de Node et répond aux
// demandes, une par ligne. Voir protocole.rs.
const fs = require("fs"), path = require("path"), { createRequire } = require("module");
const { pathToFileURL } = require("url"), { Writable, Readable } = require("stream");
const RACINE = process.env.FERON_RACINE || process.cwd();
const exiger = createRequire(path.join(RACINE, "feron.js"));

// --- Messages ---
let reste = Buffer.alloc(0);
function lireLigne() {
  for (;;) {
    const fin = reste.indexOf(10);
    if (fin >= 0) {
      const ligne = reste.toString("latin1", 0, fin);
      reste = reste.subarray(fin + 1);
      return ligne;
    }
    const morceau = Buffer.allocUnsafe(65536);
    let lus = 0;
    try { lus = fs.readSync(0, morceau, 0, morceau.length, null); } catch (e) {
      if (e.code === "EAGAIN") continue;
      if (e.code !== "EOF") throw e;
    }
    if (!lus) process.exit(0);
    reste = Buffer.concat([reste, morceau.subarray(0, lus)]);
  }
}
function envoyer(texte) {
  const octets = Buffer.from("\x01F" + texte + "\n", "latin1");
  for (let i = 0; i < octets.length;) {
    try { i += fs.writeSync(1, octets, i); } catch (e) { if (e.code !== "EAGAIN") throw e; }
  }
}
const mot = (t) => "s" + Buffer.from(String(t), "utf8").toString("base64") + ";";

// --- Objets gardés pour Feron : numéro, objet, nombre de références ---
const objets = new Map(), numeros = new Map(), fonctions = new Map(), pretees = new WeakMap();
let suivant = 1;
function garder(o) {
  let n = numeros.get(o);
  if (!n) { n = suivant++; numeros.set(o, n); objets.set(n, [o, 0]); }
  objets.get(n)[1]++;
  return n;
}
function rendre(n) {
  const place = objets.get(n);
  if (place && --place[1] <= 0) { objets.delete(n); numeros.delete(place[0]); }
}
function genre(o) {
  if (typeof o === "function") return estClasse(o) ? "classe" : "fonction";
  if (typeof o === "symbol") return "Symbol";
  return (o.constructor && o.constructor.name) || "Object";
}
// Une liste ou un objet fait seulement de données se copie ; le reste se garde.
function donnees(v, niveau, vus) {
  if (v === null || ["undefined", "boolean", "number", "string", "bigint"].includes(typeof v)) return true;
  if (typeof v !== "object" || niveau > 100 || vus.has(v)) return false;
  vus.add(v);
  let copiable = false;
  if (Array.isArray(v)) copiable = v.every((x) => donnees(x, niveau + 1, vus));
  else {
    const p = Object.getPrototypeOf(v);
    if ((p === Object.prototype || p === null) && !Object.getOwnPropertySymbols(v).length) {
      const d = Object.getOwnPropertyDescriptors(v);
      copiable = Object.values(d).every((x) => "value" in x && x.enumerable && donnees(x.value, niveau + 1, vus));
    }
  }
  vus.delete(v);
  return copiable;
}
function coder(v, copie) {
  if (v === null || v === undefined) return "n";
  switch (typeof v) {
    case "boolean": return v ? "t" : "f";
    case "bigint": return `i${v};`;
    case "number": return Number.isSafeInteger(v) && !Object.is(v, -0) ? `i${v};` : `d${v};`;
    case "string": return mot(v);
  }
  if (typeof v === "function" && pretees.has(v)) return `c${pretees.get(v)};`;
  if (copie || (typeof v === "object" && donnees(v, 0, new Set()))) {
    if (Array.isArray(v)) return `l${v.length};` + Array.from(v, (x) => coder(x, true)).join("");
    const paires = Object.entries(v);
    return `m${paires.length};` + paires.map(([c, x]) => mot(c) + coder(x, true)).join("");
  }
  return `o${garder(v)};` + mot(genre(v)).slice(1);
}
function decoder(ligne) {
  let i = 0;
  const champ = () => { const f = ligne.indexOf(";", i), c = ligne.slice(i, f); i = f + 1; return c; };
  const valeur = () => {
    switch (ligne[i++]) {
      case "n": return null;
      case "t": return true;
      case "f": return false;
      case "i": { const c = champ(), n = Number(c); return Number.isSafeInteger(n) ? n : BigInt(c); }
      case "d": return Number(champ());
      case "e": throw new TypeError("un nombre exact n'existe pas en JavaScript ; donnez décimal(x) ou texte(x)");
      case "s": return Buffer.from(champ(), "base64").toString("utf8");
      case "l": return Array.from({ length: +champ() }, valeur);
      case "m": {
        const n = +champ(), o = {};
        for (let k = 0; k < n; k++) {
          const c = valeur();
          Object.defineProperty(o, c, { value: valeur(), writable: true, enumerable: true, configurable: true });
        }
        return o;
      }
      case "r": { const n = +champ(); return n ? objets.get(n)[0] : LANGAGE; }
      case "c": return fonctionDeFeron(+champ());
    }
    throw new Error("message illisible");
  };
  return valeur();
}
function fonctionDeFeron(n) {
  if (!fonctions.has(n)) {
    const f = (...valeurs) => {
      envoyer(`l3;${mot("appel")}c${n};l${valeurs.length};${valeurs.map((v) => coder(v)).join("")}`);
      return ecouter();
    };
    fonctions.set(n, f);
    pretees.set(f, n);
  }
  return fonctions.get(n);
}
// Attend la réponse d'une fonction de Feron, et sert entre-temps ses demandes.
function ecouter() {
  for (;;) {
    const m = decoder(lireLigne());
    if (m[0] === "rendu") return m[1];
    if (m[0] === "faute") throw Object.assign(new Error(m[1]), { feron: m[2] });
    let r;
    try {
      r = traiter(m);
      if (r instanceof Differe) throw new Error("ceci ne s'attend pas pendant l'appel d'une fonction de Feron");
      r = repondre(r);
    } catch (e) { r = faute(e); }
    envoyer(r);
  }
}
const repondre = (v) => "l2;" + mot("rendu") + coder(v);
function faute(e) {
  const erreur = e instanceof Error || (e && typeof e.message === "string");
  const quoi = (erreur && e.genreFeron) || (erreur ? e.name || "Error" : typeof e);
  const origine = erreur && Number.isInteger(e.feron) ? `i${e.feron};` : "n";
  let objet = "n";
  if (erreur && !e.genreFeron && origine === "n") objet = `o${garder(e)};` + mot(genre(e)).slice(1);
  return `l5;${mot("faute")}${mot(quoi)}${mot(erreur ? e.message : String(e))}${origine}${objet}`;
}
const refuser = (quoi, message) => Object.assign(new Error(message), { genreFeron: quoi });

// --- Ce que le programme écrit passe par Feron, dans l'ordre ---
const sortie = new Writable({ decodeStrings: false, write(m, _, fini) { envoyer("l2;" + mot("ecrit") + mot(m)); fini(); } });
Object.defineProperty(process, "stdout", { get: () => sortie, configurable: true });
Object.defineProperty(process, "stdin", { get: () => Readable.from([]), configurable: true });

// --- Demandes ---
class Differe { constructor(suite) { this.suite = suite; } }
const LANGAGE = { langage: "JavaScript" };
const NATIVES = new Set([String, Number, Boolean, Symbol, BigInt, Object, Array, Function, Error]);
function estClasse(f) {
  if (!f.prototype || NATIVES.has(f)) return false;
  const texte = Function.prototype.toString.call(f);
  return /^class\b/.test(texte) || (/\[native code\]/.test(texte) && /^[A-Z]/.test(f.name));
}
// Un paquet que seul « import » sait lire : son fichier d'entrée.
function entree(nom) {
  const [, paquet, sous] = nom.match(/^((?:@[^/]+\/)?[^/]+)(.*)$/);
  for (let d = RACINE; ; d = path.dirname(d)) {
    const dossier = path.join(d, "node_modules", paquet), fiche = path.join(dossier, "package.json");
    if (fs.existsSync(fiche)) {
      const p = JSON.parse(fs.readFileSync(fiche, "utf8"));
      let x = p.exports;
      if (x && typeof x === "object" && Object.keys(x).some((c) => c.startsWith("."))) x = x["." + sous];
      while (x && typeof x === "object") x = Array.isArray(x) ? x[0] : x.node || x.import || x.default;
      return path.join(dossier, x || (sous ? sous : p.module || p.main || "index.js"));
    }
    if (d === path.dirname(d)) return null;
  }
}
function charger(nom) {
  try { return exiger(nom); } catch (e) {
    if (e.code === "MODULE_NOT_FOUND" && String(e.message).includes(`'${nom}'`))
      throw refuser("import", `le module JavaScript « ${nom} » est introuvable ; installez-le avec « feron installer npm:${nom} »`);
    if (!["ERR_REQUIRE_ESM", "ERR_PACKAGE_PATH_NOT_EXPORTED", "ERR_REQUIRE_ASYNC_MODULE"].includes(e.code)) throw e;
    const fichier = entree(nom);
    if (!fichier) throw e;
    return new Differe(import(pathToFileURL(fichier).href));
  }
}
const defaut = (o) => (o && typeof o === "object" && Object.prototype.toString.call(o) === "[object Module]" ? o.default : undefined);
function attribut(o, nom) {
  if (o === LANGAGE) {
    if (nom === "charger") return charger;
    if (nom === "require") return exiger;
    if (nom in globalThis) return globalThis[nom];
    throw refuser("attribut", `JavaScript n'a rien qui s'appelle « ${nom} »`);
  }
  if (typeof o === "function" && nom === "nouveau") return (...v) => new o(...v);
  const boite = Object(o);
  if (nom in boite) return boite[nom];
  const d = defaut(o);
  if (d !== undefined && d !== null && nom in Object(d)) return d[nom];
  throw refuser("attribut", `un objet ${genre(o)} de JavaScript n'a pas « ${nom} »`);
}
function appeler(f, soi, valeurs, nommes) {
  if (typeof f !== "function" && typeof defaut(f) === "function") f = defaut(f);
  if (typeof f !== "function") throw refuser("type", `un objet ${genre(f)} de JavaScript ne s'appelle pas`);
  // Les valeurs nommées forment l'objet d'options que JavaScript attend.
  if (Object.keys(nommes).length) valeurs = [...valeurs, nommes];
  return estClasse(f) ? new f(...valeurs) : Reflect.apply(f, soi, valeurs);
}
const CALCULS = {
  "+": (a, b) => a + b, "-": (a, b) => a - b, "*": (a, b) => a * b, "/": (a, b) => a / b,
  "%": (a, b) => a % b, "**": (a, b) => a ** b,
};
function comparer(op, a, b) {
  switch (op) {
    case "==": return a === b;
    case "!=": return a !== b;
    case "<": return a < b;
    case "<=": return a <= b;
    case ">": return a > b;
    case ">=": return a >= b;
  }
  if (b instanceof Map || b instanceof Set) return b.has(a);
  return b && b[Symbol.iterator] ? [...b].includes(a) : a in b;
}
function ecrire(o) {
  if (o === LANGAGE) return "<JavaScript>";
  if (typeof o === "function") return `<${genre(o)} ${o.name || "sans nom"} de JavaScript>`;
  if (o instanceof Error) return `${o.name} : ${o.message}`;
  if (typeof o !== "symbol" && typeof o.toString === "function" && o.toString !== Object.prototype.toString && !Array.isArray(o)) return String(o);
  return require("util").inspect(o, { depth: 2 });
}
function traiter([quoi, rendus, ...v]) {
  rendus.forEach(rendre);
  switch (quoi) {
    case "bonjour": return process.version;
    case "charger": return charger(v[0]);
    case "depuis": {
      const [chemin, nom] = v;
      if (chemin) return suite(charger(chemin.replaceAll(".", "/")), (m) => attribut(m, nom));
      return nom in globalThis ? globalThis[nom] : charger(nom);
    }
    case "attribut": return attribut(v[0], v[1]);
    case "changer": v[0][v[1]] = v[2]; return null;
    case "retirer": delete v[0][v[1]]; return null;
    case "appeler": return appeler(v[0], undefined, v[1], v[2]);
    case "methode": return appeler(attribut(v[0], v[1]), v[0], v[2], v[3]);
    case "element": {
      const [o, c] = v;
      if (o instanceof Map) return o.get(c);
      return o[typeof c === "number" && c < 0 && "length" in o ? o.length + c : c];
    }
    case "changer_element": if (v[0] instanceof Map) v[0].set(v[1], v[2]); else v[0][v[1]] = v[2]; return null;
    case "retirer_element":
      if (v[0] instanceof Map) v[0].delete(v[1]);
      else if (Array.isArray(v[0])) v[0].splice(v[1], 1);
      else delete v[0][v[1]];
      return null;
    case "calculer":
      if (!CALCULS[v[0]]) throw refuser("type", `« ${v[0]} » ne s'emploie pas avec un objet de JavaScript`);
      return CALCULS[v[0]](v[1], v[2]);
    case "comparer": return comparer(...v);
    case "vrai": return "length" in Object(v[0]) && typeof v[0] !== "function" ? v[0].length > 0 : !!v[0];
    case "texte": return ecrire(v[0]);
    case "longueur": {
      const n = v[0].length ?? v[0].size;
      if (typeof n !== "number") throw refuser("type", `un objet ${genre(v[0])} de JavaScript n'a pas de longueur`);
      return n;
    }
    case "paires": return v[0] instanceof Map ? Object.fromEntries(v[0]) : { ...v[0] };
    case "est_un": return typeof v[1] === "function" && v[0] instanceof v[1];
    case "iterer": {
      const o = v[0];
      if (o && o[Symbol.asyncIterator]) return new Lecteur(o[Symbol.asyncIterator]());
      if (o && o[Symbol.iterator]) return new Lecteur(o[Symbol.iterator]());
      throw refuser("type", `un objet ${genre(o)} de JavaScript ne se parcourt pas`);
    }
    case "suivant": {
      const pas = v[0].suite.next(), lu = (p) => (p.done ? [] : [p.value]);
      return pas instanceof Promise ? new Differe(pas.then(lu)) : new Un(lu(pas));
    }
    case "attendre": return new Differe(Promise.resolve(v[0]));
    case "fermer": {
      const f = v[0][Symbol.dispose] || v[0][Symbol.asyncDispose] || v[0].close;
      const r = typeof f === "function" ? f.call(v[0]) : null;
      return r instanceof Promise ? new Differe(r.then(() => null)) : null;
    }
  }
  throw new Error("demande inconnue : " + quoi);
}
class Lecteur { constructor(suite) { this.suite = suite; } }
// Une liste d'un élément, à envoyer telle quelle même si l'élément se garde.
class Un { constructor(valeurs) { this.valeurs = valeurs; } }
const suite = (v, f) => (v instanceof Differe ? new Differe(v.suite.then(f)) : f(v));
const conclure = (v) => (v instanceof Un ? `l2;${mot("rendu")}l${v.valeurs.length};${v.valeurs.map((x) => coder(x)).join("")}` : repondre(v));

process.on("uncaughtException", (e) => { process.stderr.write(`JavaScript : ${(e && e.stack) || e}\n`); process.exit(1); });
(async () => {
  for (;;) {
    let r;
    try {
      let v = traiter(decoder(lireLigne()));
      // La boucle d'événements ne tourne que pendant une attente.
      if (v instanceof Differe) {
        v = await v.suite;
        if (Array.isArray(v) && v.length < 2 && !donnees(v, 0, new Set())) v = new Un(v);
      }
      r = conclure(v);
    } catch (e) { r = faute(e); }
    envoyer(r);
  }
})();
