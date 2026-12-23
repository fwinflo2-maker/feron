import { statSync } from "node:fs";
import { join } from "node:path";
import type { CSSProperties } from "react";
import Image from "next/image";
import Link from "next/link";
import { AileVivante } from "@/components/AileVivante";
import { Bibliotheques } from "@/components/Bibliotheques";
import { Braises } from "@/components/Braises";
import { Chantiers } from "@/components/Chantiers";
import { Code, colorer } from "@/components/Code";
import { Commande } from "@/components/Commande";
import { Console } from "@/components/Console";
import { Coupe } from "@/components/Coupe";
import { ErreurVivante, type Cas } from "@/components/ErreurVivante";
import { Etabli } from "@/components/Etabli";
import { Forge } from "@/components/Forge";
import { Signe } from "@/components/Logo";
import { Telecharger } from "@/components/Telecharger";
import { Traduction } from "@/components/Traduction";
import apercu from "@/contenu/apercu.json";
import { DESSINS, source } from "@/lib/dessins";
import { EXEMPLES, NOMBRE_EXEMPLES, PUBLICS } from "@/lib/exemples";
import { executerIci } from "@/lib/feron-construction";
import { construirePlan } from "@/lib/plan";
import { cellule } from "./docs/_tableau";
import { GENERATIONS, STATUTS } from "@/lib/generations";
import { DEPOT, DOCS, TELECHARGEMENT, VERSION } from "@/lib/site";
import { LECONS } from "@/lib/visite";
import "./accueil.css";

// Chaque réponse affichée sur cette page est produite par Feron pendant la
// construction du site ; une réponse inattendue arrête la construction.

const OUVRAGES = [
  {
    nom: "Des mots",
    code: `mots = ["si", "pour", "fonction"]

pour mot dans mots:
    afficher(f"« {mot} » est du français.")

afficher("Et c'est un programme.")`,
  },
  {
    nom: "Une décision",
    code: `heure = 9

si heure < 18:
    afficher("Bonjour le monde.")
sinon:
    afficher("Bonsoir le monde.")`,
  },
  {
    nom: "Un calcul",
    code: `notes = [12, 15, 18]

fonction moyenne(valeurs):
    retourner somme(valeurs) / longueur(valeurs)

afficher("Moyenne :", moyenne(notes))`,
  },
];

// Les réponses de Python ont été relevées avec Python 3.13.
const DECISIONS = [
  {
    question: "Arrondir 2,5",
    feron: "arrondir(2.5)",
    python: "round(2.5)",
    reponsePython: "2",
    raison: "Feron arrondit comme on l'apprend à l'école.",
  },
  {
    question: "Ajouter 1 à « vrai »",
    feron: "vrai + 1",
    python: "True + 1",
    reponsePython: "2",
    raison: "Un booléen n'est pas un nombre. Ce mélange cache souvent une faute.",
  },
  {
    question: "Dépasser le plus grand décimal",
    feron: "1e308 * 10",
    python: "1e308 * 10",
    reponsePython: "inf",
    raison: "Un calcul impossible ne doit pas passer pour un résultat.",
  },
  {
    question: "Chercher une valeur absente",
    feron: "afficher([1, 2].position(5))",
    python: "print([1, 2].index(5))",
    reponsePython: "ValueError: 5 is not in list",
    raison: "Ne pas trouver est une réponse, pas une panne.",
  },
];

const ERREURS = [
  { nom: "Faute de frappe", code: 'longeur("Feron")', corrige: 'longueur("Feron")' },
  { nom: "Types", code: '"prix" + 25', corrige: 'afficher("prix", 25)' },
  { nom: "Clé absente", code: '{"pain": 150}["lait"]', corrige: '{"pain": 150}.obtenir("lait", 0)' },
  { nom: "Mot anglais", code: "3 > 2 et True", corrige: "3 > 2 et vrai" },
];

// Où chaque capacité fonctionne aujourd'hui.
const LIEUX: { nom: string; ici: string; navigateur: string }[] = [
  { nom: "Le langage, ses fonctions et ses erreurs expliquées", ici: "Oui", navigateur: "Oui" },
  { nom: "Un programme réparti en plusieurs fichiers", ici: "Oui", navigateur: "Non" },
  { nom: "Lire et écrire des fichiers", ici: "Oui", navigateur: "Non" },
  { nom: "NumPy, pandas, Flask et les bibliothèques Python", ici: "Oui, Python est compris", navigateur: "Non" },
  { nom: "Demander d'où vient une valeur, annuler une opération ratée", ici: "Oui", navigateur: "Oui" },
  { nom: "Dates, hasard, maths, JSON et CSV sans Python", ici: "Oui", navigateur: "Oui" },
  { nom: "Des paquets écrits en Feron, à partager", ici: "Oui", navigateur: "Non" },
];

const PALIERS = ["Les premiers mots", "Décider, répéter", "Organiser", "Construire"];
const PAR_PALIER = Math.ceil(LECONS.length / PALIERS.length);

const INSTRUCTION = "total = 3 * (4 + 1)";
const CALCULS = ["4 + 1", "3 * 5"];

/** Garde les guillemets français collés à leur mot. */
const coller = (texte: string) => texte.replaceAll("« ", "«\u00a0").replaceAll(" »", "\u00a0»");

async function repondre(code: string): Promise<string> {
  const { sortie, valeur, erreur } = await executerIci(code);
  if (erreur) throw new Error(`« ${code} » devrait fonctionner : ${erreur.message}`);
  return sortie.trimEnd() || valeur || "rien";
}

async function examiner(e: (typeof ERREURS)[number]): Promise<Cas> {
  const { erreur } = await executerIci(e.code);
  if (!erreur) throw new Error(`« ${e.code} » devrait donner une erreur`);
  return {
    ...e,
    ...erreur,
    message: coller(erreur.message),
    aide: erreur.aide && coller(erreur.aide),
    reponse: await repondre(e.corrige),
  };
}

export default async function Accueil() {
  const plan = await construirePlan("(2 + 3) * 4", executerIci);
  const ouvrages = await Promise.all(OUVRAGES.map(async (o) => ({ ...o, sortie: await repondre(o.code) })));
  const decisions = await Promise.all(
    DECISIONS.map(async (d) => {
      const { sortie, valeur, erreur } = await executerIci(d.feron);
      return { ...d, refus: Boolean(erreur), reponse: erreur ? coller(`${erreur.genre}\u00a0: ${erreur.message}`) : sortie.trimEnd() || valeur };
    }),
  );
  const cas = await Promise.all(ERREURS.map(examiner));
  const premier = await repondre(source(DESSINS[0], DESSINS[0].reglages.map((r) => r.valeur)));
  const exemples = EXEMPLES.flatMap((g) => g.exemples);
  const chantiers = await Promise.all(
    PUBLICS.map(async ({ exemple, ...c }) => {
      const e = exemples.find((x) => x.id === exemple);
      if (!e) throw new Error(`L'exemple « ${exemple} » n'existe pas`);
      return { ...c, sortie: await repondre(e.code) };
    }),
  );
  const poids = Math.round(statSync(join(process.cwd(), "public/feron.wasm")).size / 1024);
  const guides = DOCS.filter((d) => d.groupe === "Guides pratiques");

  return (
    <div className="accueil">
      <section className="hero">
        <AileVivante />
        <div className="large hero-in">
          <div className="hero-texte">
            <h1>Le français devient un langage de programmation.</h1>
            <p>
              Découvrez Feron, une nouvelle approche de la programmation qui associe une syntaxe française à une
              véritable technologie d'exécution, conçue pour repousser les possibilités du développement logiciel.
            </p>
            <div className="actions">
              <a className="bouton" href="#essayer">
                Essayer Feron
              </a>
              <a className="bouton contour" href="#architecture">
                Explorer la technologie
              </a>
            </div>
          </div>
        </div>
        <Etabli ouvrages={ouvrages} />
      </section>

      <section className="section philosophie" id="philosophie">
        <div className="large">
          <div className="philo-tete">
            <h2>Et si programmer devenait plus naturel ?</h2>
            <p>
              On réfléchit mieux dans la langue que l'on habite. Feron part de là : des mots que l'on comprend, et la
              rigueur d'un vrai langage informatique derrière chacun d'eux.
            </p>
          </div>
          <div className="philo-lecture">
            <Traduction />
            <dl className="raisons">
              <div>
                <dt>Lire</dt>
                <dd>« tant que », « sinon », « retourner » : un programme se relit à voix haute, même par qui ne code pas.</dd>
              </div>
              <div>
                <dt>Comprendre</dt>
                <dd>La syntaxe, les erreurs et la documentation parlent la même langue. Reste la logique à apprendre.</dd>
              </div>
              <div>
                <dt>Exprimer</dt>
                <dd>Classes, fonctions anonymes, décorateurs, compréhensions : le vocabulaire est simple, le langage est complet.</dd>
              </div>
            </dl>
          </div>

          <div className="decisions">
            <div className="decisions-tete">
              <h3>Pas une traduction. Des décisions.</h3>
              <p>
                Changer les mots ne suffit pas à faire un langage. Devant la même question, Feron répond parfois autrement
                que Python, et chaque écart a une raison.
              </p>
            </div>
            <div className="decisions-liste" role="table" aria-label="La même question posée à Feron et à Python">
              <div role="row" className="decisions-titres">
                <span role="columnheader">Question</span>
                <span role="columnheader">Feron</span>
                <span role="columnheader">Python</span>
                <span role="columnheader">Pourquoi</span>
              </div>
              {decisions.map((d) => (
                <div role="row" key={d.question}>
                  <strong role="cell">{d.question}</strong>
                  <div role="cell" className="decision-feron" data-refus={d.refus || undefined}>
                    <code>{colorer(d.feron, "feron")}</code>
                    <b>{d.reponse}</b>
                  </div>
                  <div role="cell" className="decision-python">
                    <code>{d.python}</code>
                    <b>{d.reponsePython}</b>
                  </div>
                  <p role="cell">{d.raison}</p>
                </div>
              ))}
            </div>
            <p className="suite-liens">
              <Link href="/pourquoi">Pourquoi programmer en français</Link>
              <Link href="/docs/depuis-python">Toutes les différences avec Python</Link>
            </p>
          </div>
        </div>
      </section>

      <section className="atelier-vif" id="essayer">
        <div className="large">
          <div className="atelier-tete">
            <h2>
              <span>Écrivez.</span> <span>Exécutez.</span> <span>Créez.</span>
            </h2>
            <p>
              Voici la vraie console de Feron. L'interpréteur tourne dans votre navigateur et votre code ne quitte pas
              votre appareil. Pour commencer, remplacez 10 par 14, puis exécutez : Chantal change de camp.
            </p>
          </div>
          <Console lignes={11} />
          <p className="atelier-note">
            Les fichiers et les bibliothèques Python demandent la version à installer.{" "}
            <Link href="/console">Ouvrir la console en pleine page</Link>
          </p>
        </div>
        <div className="ouverture-in" id="dessiner">
          <h3>
            <span>Changez un nombre.</span> <span>Le dessin suit.</span>
          </h3>
          <Braises depart={premier} />
        </div>
      </section>

      <section id="architecture" className="architecture">
        <div className="section">
          <div className="large">
            <div className="archi-tete">
              <h2>Derrière la simplicité, une véritable architecture.</h2>
              <p>
                Feron ne convertit pas votre programme en Python. Il possède son propre interpréteur, écrit en Rust, qui
                lit, vérifie et exécute chaque instruction. Voici le trajet réel de l'une d'elles.
              </p>
            </div>
            <Coupe
              source={INSTRUCTION}
              resultat={await executerIci(INSTRUCTION)}
              calculs={await Promise.all(CALCULS.map(async (c): Promise<[string, string]> => [c, await repondre(c)]))}
              valeur={await repondre(`${INSTRUCTION}\ntotal`)}
              poids={poids}
            />
            <ul className="preuves-moteur">
              <li>Un noyau en Rust, sans bibliothèque externe.</li>
              <li>Aucun code « unsafe » dans ce noyau : le compilateur le refuse.</li>
              <li>90 000 programmes tirés au hasard à chaque série de tests, pour vérifier qu'aucun ne le fait planter.</li>
              <li>
                Des tests sur Windows, Linux et macOS à chaque changement publié. <a href={DEPOT}>Vérifier dans le code</a>
              </li>
            </ul>
          </div>
        </div>
        <div className="section-forge" role="region" aria-label="Comment Feron calcule">
          <Forge plan={plan} mode="defilement">
            <h3 className="grand">Voyez la machine penser.</h3>
          </Forge>
          <div className="large forge-suite">
            <p>
              Jetons, arbre et valeurs viennent de l'interpréteur lui-même.{" "}
              <Link href="/technologie">Voir où en est le moteur, axe par axe</Link>
            </p>
            <Link className="bouton contour" href="/atelier">
              Animer votre propre calcul
            </Link>
          </div>
        </div>
      </section>

      <section className="section capacites" id="capacites">
        <div className="large capacites-tete">
          <h2>
            <span>Un langage.</span> <span>De nombreuses possibilités.</span>
          </h2>
          <p>Cinq personnes, cinq programmes. Le résultat affiché est celui que Feron a donné.</p>
        </div>
        <Chantiers chantiers={chantiers} />
        <p className="large suite-liens">
          <Link href="/exemples">Parcourir les {NOMBRE_EXEMPLES} exemples</Link>
          <Link href="/construire">Créer, vérifier et partager un projet</Link>
        </p>
      </section>

      <section className="section marine" id="bibliotheques">
        <div className="large">
          <div className="eco-tete">
            <h2>Vos possibilités ne s'arrêtent pas à Feron.</h2>
            <p>
              Feron charge le vrai Python et ses bibliothèques, sans les imiter. C'est un accélérateur, pas une béquille :
              un programme qui n'en a pas besoin ne le démarre jamais.
            </p>
          </div>
          <Bibliotheques />
          <div className="lieux">
            <h3>Ce qui marche, et où</h3>
            <table>
              <thead>
                <tr>
                  <th scope="col">Capacité</th>
                  <th scope="col">Sur votre ordinateur</th>
                  <th scope="col">Dans le navigateur</th>
                </tr>
              </thead>
              <tbody>
                {LIEUX.map((l) => (
                  <tr key={l.nom}>
                    <th scope="row">{l.nom}</th>
                    <td>{l.ici}</td>
                    <td data-non={l.navigateur === "Non" || undefined}>{l.navigateur}</td>
                  </tr>
                ))}
              </tbody>
            </table>
            <p className="suite-liens">
              <Link href="/docs/bibliotheque">Les modules de Feron</Link>
              <Link href="/docs/paquets">Partager un paquet</Link>
              <Link href="/docs/python">Utiliser une bibliothèque Python</Link>
            </p>
          </div>
        </div>
      </section>

      <section className="section" id="apprendre">
        <div className="large">
          <h2 className="titre-long">De votre première instruction à votre premier projet.</h2>
          <ol className="terrasses">
            {PALIERS.map((nom, p) => (
              <li key={nom} style={{ "--palier": p } as CSSProperties}>
                <h3>{nom}</h3>
                <ol start={p * PAR_PALIER + 1}>
                  {LECONS.slice(p * PAR_PALIER, (p + 1) * PAR_PALIER).map((l) => (
                    <li key={l.id}>
                      <Link href={`/visite/${l.id}`}>{l.titre}</Link>
                    </li>
                  ))}
                </ol>
              </li>
            ))}
            <li className="terrasse-projet" style={{ "--palier": PALIERS.length } as CSSProperties}>
              <h3>Votre projet</h3>
              <ul>
                <li>
                  <Link href="/docs/premier-projet">Un premier vrai projet</Link>
                </li>
                <li>
                  <Link href={guides[0].href}>{guides.length} guides pratiques</Link>
                </li>
                <li>
                  <Link href="/exemples">{NOMBRE_EXEMPLES} exemples à modifier</Link>
                </li>
                <li>
                  <Link href="/docs">Toute la documentation</Link>
                </li>
              </ul>
            </li>
          </ol>
          <div className="apprendre-suite">
            <Link className="bouton" href={`/visite/${LECONS[0].id}`}>
              Commencer la première leçon
            </Link>
            <p>{LECONS.length} leçons courtes, chacune avec un programme à exécuter et un essai à faire.</p>
          </div>

          <div className="blocage">
            <div>
              <h3 className="grand">Vous bloquez ? Feron vous montre où.</h3>
              <p>La ligne, la colonne, la cause et souvent la correction, en français.</p>
              <p>
                <Link href="/docs/erreurs">Apprendre à lire une erreur</Link>
              </p>
            </div>
            <ErreurVivante cas={cas} />
          </div>
        </div>
      </section>

      <section className="section installer" id="installer">
        <div className="large installer-in">
          <div>
            <h2>Emportez la forge chez vous.</h2>
            <p>
              Gratuit, sous licence MIT. Rien d'autre à installer : Python est compris, et n'importe quel éditeur de texte
              convient.
            </p>
            {TELECHARGEMENT && <Telecharger />}
          </div>
          <ol className="premiers-gestes">
            <li>
              <h3>Créez un projet</h3>
              <Commande>feron nouveau mon-projet</Commande>
              <p>
                Le dossier contient un programme, <code>principal.feron</code>, et la liste de ses bibliothèques.
              </p>
            </li>
            <li>
              <h3>Exécutez-le</h3>
              <Commande>{"cd mon-projet\nferon principal.feron"}</Commande>
              <p className="geste-reponse">
                <samp>Bonjour, tout le monde !</samp>
              </p>
            </li>
            <li>
              <h3>Ajoutez une bibliothèque</h3>
              <Commande>feron installer numpy</Commande>
              <p>Elle reste dans le projet et n'encombre pas le reste de l'ordinateur.</p>
            </li>
          </ol>
          <p className="suite-liens">
            <Link href="/docs/demarrer">Lire le guide d'installation</Link>
            <Link href="/docs/commandes">Toutes les commandes</Link>
            <Link href="/docs/nouveautes">Ce que contient la version {VERSION}</Link>
          </p>
        </div>
      </section>

      <section className="avenir" id="avenir">
        <div className="large">
          <div className="avenir-tete">
            <h2>Ce n'est que le commencement.</h2>
            <p>
              Ne pas suivre les limites de la programmation. Imaginer ce qui vient après. Voici la direction, en cinq
              générations. Plusieurs avancent en même temps ; aucune n'est terminée.
            </p>
          </div>
          <ol className="generations">
            {GENERATIONS.map((g) => (
              <li key={g.id} data-statut={g.statut}>
                <h3>{g.nom}</h3>
                <div>
                  <p>
                    <strong>{cellule(g.titre)}</strong> {cellule(g.texte)}
                  </p>
                  <p className="critere">
                    <span className="statut" data-statut={g.statut}>
                      {STATUTS[g.statut].nom}
                    </span>
                    <Link href={`/docs/feuille-de-route#${g.id}`}>
                      Objectifs et critères<span className="invisible"> : {g.nom}</span>
                    </Link>
                  </p>
                </div>
              </li>
            ))}
          </ol>

          <div className="essai-avenir">
            <div>
              <h3 className="grand">Un programme qui explique ses résultats.</h3>
              <p>
                Demandez <code>pourquoi</code>, et Feron remonte jusqu'à la ligne d'où vient chaque valeur. Cette capacité
                et les deux suivantes font partie du langage depuis la version 0.4.0.
              </p>
              <p className="suite-liens">
                <Link href="/docs/pourquoi">Les essayer</Link>
              </p>
            </div>
            <div className="apercu">
              <Code>{apercu.pourquoi.code}</Code>
              <pre className="sortie">{apercu.pourquoi.sortie}</pre>
            </div>
            <div className="apercu">
              <h4>Une formule toujours à jour</h4>
              <Code>{apercu.toujours.code}</Code>
              <pre className="sortie">{apercu.toujours.sortie}</pre>
            </div>
            <div className="apercu">
              <h4>Une opération complète, ou rien</h4>
              <Code>{apercu.toutOuRien.code}</Code>
              <pre className="sortie">{apercu.toutOuRien.sortie}</pre>
            </div>
          </div>

          <div className="question">
            <p>Qu'est-ce que Feron pourrait faire mieux, plus vite, plus simplement ou plus sûrement que les autres ?</p>
            <p className="suite-liens">
              <Link href="/docs/vision">Notre réponse, langage par langage</Link>
              <Link href="/docs/mesures">Les mesures, bonnes et mauvaises</Link>
              <Link href="/docs/feuille-de-route">La feuille de route</Link>
            </p>
          </div>
        </div>
      </section>

      <section className="section" id="createur">
        <div className="large createur">
          <div className="portrait">
            <Image
              src="/winamou-florent.webp"
              alt="Portrait de Winamou Florent"
              width={800}
              height={890}
              sizes="(max-width: 800px) 90vw, 340px"
            />
          </div>
          <div>
            <blockquote>
              <p>
                « Feron vient du latin ferō, porter. Il porte un interpréteur en Rust et les bibliothèques de Python,
                avec des mots que l'on comprend dès la première lecture. »
              </p>
            </blockquote>
            <h3>Winamou Florent</h3>
            <p className="titre">Ingénieur en génie logiciel, NEXUS TECHNOLOGIES</p>
          </div>
        </div>
      </section>

      <section className="rejoindre" id="rejoindre">
        <Signe clair />
        <div className="large">
          <h2>
            <span>Le code change de langage.</span> <span>La vision change d'échelle.</span>
          </h2>
          <p>
            Feron est jeune, libre et ouvert à tous, francophones ou non. Il avancera avec celles et ceux qui l'essaient,
            l'enseignent et l'écrivent.
          </p>
          <div className="actions">
            <Link className="bouton" href="/console">
              Essayer Feron
            </Link>
            <a className="bouton contour" href={TELECHARGEMENT ?? "#installer"}>
              Télécharger Feron
            </a>
            <a className="bouton contour" href={DEPOT}>
              Contribuer au projet sur GitHub
            </a>
          </div>
        </div>
      </section>
    </div>
  );
}
