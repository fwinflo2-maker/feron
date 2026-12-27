import { statSync } from "node:fs";
import { join } from "node:path";
import Image from "next/image";
import Link from "next/link";
import { AileVivante } from "@/components/AileVivante";
import { Bibliotheques } from "@/components/Bibliotheques";
import { Braises } from "@/components/Braises";
import { Console } from "@/components/Console";
import { Emplois } from "@/components/Emplois";
import { Etabli } from "@/components/Etabli";
import { Lecture } from "@/components/Lecture";
import { Signe } from "@/components/Logo";
import { Moteur } from "@/components/Moteur";
import { Remontee } from "@/components/Remontee";
import { Telecharger } from "@/components/Telecharger";
import { Toujours } from "@/components/Toujours";
import { ToutOuRien } from "@/components/ToutOuRien";
import { Trajectoires } from "@/components/Trajectoires";
import { COMMANDE, PAIE, commande, paie, remise, suivi } from "@/lib/capacites";
import { DESSINS, source } from "@/lib/dessins";
import { EMPLOIS } from "@/lib/emplois";
import { NOMBRE_EXEMPLES } from "@/lib/exemples";
import { executerIci } from "@/lib/feron-construction";
import { tracer } from "@/lib/moteur";
import { DEPOT, TELECHARGEMENT, VERSION } from "@/lib/site";
import { LECONS } from "@/lib/visite";
import { Tableau } from "./docs/_tableau";
import "./accueil.css";

// Chaque réponse affichée sur cette page est produite par Feron pendant la
// construction du site ; une réponse inattendue arrête la construction.

const OUVRAGES = [
  {
    nom: "Justifier",
    code: `heures = 160
taux = 15
brut = heures * taux
retenues = 528
net = brut - retenues

pourquoi net`,
  },
  {
    nom: "Tenir à jour",
    code: `facture = {"cahier": 12, "livre": 45}
toujours total = somme(facture.valeurs())

afficher("Total :", total)
facture["stylo"] = 3
afficher("Total :", total)`,
  },
  {
    nom: "Annuler",
    code: `stock = {"cahier": 40, "règle": 3}
tout ou rien:
    stock["cahier"] -= 5
    stock["règle"] -= 4
    exige stock["règle"] >= 0, "il manque une règle"
sauf comme erreur:
    afficher("Annulé :", erreur)
afficher(stock)`,
  },
];

// Tout ce qui est dit d'un autre langage a sa source dans /docs/comparaison.
const BESOINS = [
  [
    "Expliquer un montant",
    "`pourquoi` rédige l'explication, étape par étape",
    "Excel montre les cellules d'une formule. Python se suit pas à pas dans un débogueur",
  ],
  [
    "Garder une valeur à jour",
    "`toujours`, devant une variable ordinaire",
    "`property` en Python et `get` en JavaScript, dans une classe ou un objet",
  ],
  [
    "Annuler une opération qui échoue",
    "`tout ou rien` remet la mémoire comme avant",
    "Une base de données annule ce qu'elle contient, depuis Python ou Java. Feron aussi en a besoin pour ce qui doit durer",
  ],
  [
    "Compter l'argent au centime",
    "`exact` n'arrondit jamais sans qu'on le demande",
    "Python, Java, C# et COBOL ont leur type décimal. JavaScript, Go et Rust n'en fournissent pas",
  ],
  [
    "Lire le code et ses erreurs",
    "En français, des mots du langage aux messages",
    "En anglais pour les mots du langage. Les fonctions d'Excel ont des noms français",
  ],
  [
    "Trouver de l'aide et du travail",
    "Très peu de gens écrivent en Feron, encore en version 0",
    "Un langage répandu est le bon choix",
  ],
];

const AILLEURS = [
  ["Python", "Analyser des données, faire de l'apprentissage automatique"],
  ["JavaScript", "Une page web qui réagit, et son serveur"],
  ["Kotlin ou Java", "Une application Android"],
  ["C#", "Une application pour téléphone et ordinateur à la fois"],
  ["Go", "Un service réseau, avec beaucoup de tâches en même temps"],
  ["Rust", "La vitesse, la mémoire, un appareil embarqué"],
];

const INSTRUCTIONS = ["total = 3 * (4 + 1)", "admis = 14 >= 10 et non faux", 'phrase = "Fer" + "on" * 3'];

async function repondre(code: string): Promise<string> {
  const { sortie, valeur, erreur } = await executerIci(code);
  if (erreur) throw new Error(`« ${code} » devrait fonctionner : ${erreur.message}`);
  return sortie.trimEnd() || valeur || "rien";
}

export default async function Accueil() {
  const ouvrages = await Promise.all(OUVRAGES.map(async (o) => ({ ...o, sortie: await repondre(o.code) })));
  const premier = await repondre(source(DESSINS[0], DESSINS[0].reglages.map((r) => r.valeur)));
  const emplois = await Promise.all(
    EMPLOIS.map(async (e) => ({
      ...e,
      essais: await Promise.all(e.essais.map(async (x) => ({ ...x, sortie: await repondre(x.code) }))),
    })),
  );
  const trajets = await Promise.all(INSTRUCTIONS.map((i) => tracer(i, executerIci)));
  const poids = Math.round(statSync(join(process.cwd(), "public/feron.wasm")).size / 1024);

  return (
    <div className="accueil">
      <section className="hero">
        <AileVivante />
        <div className="large hero-in">
          <div className="hero-texte">
            <h1>Le langage en français qui justifie ses résultats.</h1>
            <p>
              Un programme Feron explique ses montants, tient ses règles et ne laisse rien à moitié fait. Son moteur est écrit
              en Rust, et il tourne déjà dans cette page.
            </p>
            <div className="actions">
              <Link className="bouton" href="/console">
                Ouvrir la console
              </Link>
              <Link className="bouton contour" href={TELECHARGEMENT}>
                Télécharger
              </Link>
              <Link className="hero-lien" href="/docs">
                Lire la documentation
              </Link>
            </div>
          </div>
        </div>
        <Etabli ouvrages={ouvrages} />
      </section>

      <section className="section philosophie" id="philosophie">
        <div className="large">
          <div className="philo-tete">
            <h2>Un calcul que l'on peut relire, puis défendre.</h2>
            <p>
              Un montant finit toujours par être discuté. La personne qui connaît la règle n'est pas toujours celle qui
              programme. Dans Feron, elles lisent le même texte. Changez le client ou le montant : la phrase et les lignes
              suivies s'éclairent ensemble.
            </p>
          </div>
          <Lecture depart={await repondre(remise("école", 240))} />
          <p className="suite-liens">
            <Link href="/pourquoi">Pourquoi un langage de plus</Link>
            <Link href="/docs/comparaison">Feron et les autres langages</Link>
          </p>
        </div>
      </section>

      <section className="instructions" id="instructions">
        <div className="large">
          <header className="instructions-tete">
            <h2>Trois instructions qui changent ce qu'un programme sait faire.</h2>
            <p>
              Elles font partie du langage, sans bibliothèque à ajouter. Bougez les curseurs : le vrai moteur refait le
              calcul ici.
            </p>
          </header>
          <article className="acte" id="instruction-pourquoi">
            <header>
              <h3>
                <code>pourquoi</code>
              </h3>
              <p>Un résultat sait d'où il vient.</p>
            </header>
            <Remontee depart={await repondre(paie(PAIE))} />
          </article>
          <article className="acte inverse" id="instruction-toujours">
            <header>
              <h3>
                <code>toujours</code>
              </h3>
              <p>Une règle écrite une fois reste vraie.</p>
            </header>
            <Toujours depart={await repondre(suivi(COMMANDE))} />
          </article>
          <article className="acte" id="instruction-tout-ou-rien">
            <header>
              <h3>
                <code>tout ou rien</code>
              </h3>
              <p>Si une étape échoue, la mémoire redevient ce qu'elle était.</p>
            </header>
            <ToutOuRien depart={await repondre(commande(4, true))} />
          </article>
          <p className="suite-liens">
            <Link href="/docs/pourquoi">Leurs règles et leurs limites</Link>
          </p>
        </div>
      </section>

      <section className="section comparer" id="comparaison">
        <div className="large">
          <div className="philo-tete">
            <h2>Feron, face aux autres langages.</h2>
            <p>
              D'autres savent déjà faire une partie de ce que fait Feron, et mieux que lui sur bien des terrains. Voici où il se
              distingue, et quand prendre un autre outil.
            </p>
          </div>
          <Tableau titres={["Le besoin", "En Feron", "Ailleurs"]} lignes={BESOINS} />
          <h3 className="ailleurs-titre">Quand choisir un autre langage</h3>
          <dl className="ailleurs">
            {AILLEURS.map(([langage, terrain]) => (
              <div key={langage}>
                <dt>{langage}</dt>
                <dd>{terrain}</dd>
              </div>
            ))}
          </dl>
          <p className="suite-liens">
            <Link href="/docs/comparaison">La comparaison complète, avec ses sources</Link>
            <Link href="/docs/depuis-python">Venir de Python</Link>
            <Link href="/docs/mesures">La vitesse, mesurée</Link>
          </p>
        </div>
      </section>

      <section className="section capacites" id="capacites">
        <div className="large">
          <h2>Ils avaient une question. Le programme répond.</h2>
          <Emplois emplois={emplois} />
          <p className="suite-liens">
            <Link href="/exemples">Parcourir les {NOMBRE_EXEMPLES} exemples</Link>
            <Link href="/construire">Créer, vérifier et partager un projet</Link>
          </p>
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
            Les fichiers et les bibliothèques externes demandent la version à installer.{" "}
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

      <section className="section architecture" id="architecture">
        <div className="large">
          <div className="archi-tete">
            <h2>Suivez une instruction dans le moteur.</h2>
            <p>
              Feron a son propre interpréteur, écrit en Rust. Il lit, vérifie et exécute chaque ligne. Voici le trajet réel de
              l'une d'elles.
            </p>
          </div>
          <Moteur trajets={trajets} />

          <div className="mondes">
            <h3>Un seul moteur, deux endroits.</h3>
            <div className="monde">
              <h4>Votre ordinateur</h4>
              <div className="monde-dedans">
                <p className="noyau">
                  <strong>Noyau Rust</strong>
                  Sans bibliothèque externe ni code « unsafe ».
                </p>
                <p className="option">
                  <strong>Python, si le programme le demande</strong>
                  Pour une bibliothèque externe, <code>ouvrir</code> ou <code>attendre</code>. Sinon, il ne démarre pas.
                </p>
              </div>
              <p>La commande feron lit vos fichiers et vos modules.</p>
            </div>
            <div className="monde">
              <h4>Votre navigateur</h4>
              <div className="monde-dedans">
                <p className="noyau">
                  <strong>Le même noyau Rust</strong>
                  Compilé en WebAssembly : {poids} Ko.
                </p>
              </div>
              <p>Sans installation, sans serveur, sans Python. Votre code reste chez vous.</p>
            </div>
            <ul>
              <li>90 000 programmes tirés au hasard à chaque série de tests, pour vérifier qu'aucun ne le fait planter.</li>
              <li>
                Des tests sur Windows, Linux et macOS à chaque changement publié. <a href={DEPOT}>Vérifier dans le code</a>
              </li>
            </ul>
          </div>
        </div>
      </section>

      <section className="section marine" id="bibliotheques">
        <div className="large">
          <div className="eco-tete">
            <h2>Pour l'IA, les données et le web, des bibliothèques.</h2>
            <p>
              Elles existent déjà et appartiennent à leurs auteurs. Un programme Feron les importe avec des mots français.
              Elles demandent Python, compris dans les fichiers à télécharger ; sans elles, il ne démarre pas.
            </p>
          </div>
          <Bibliotheques />
          <p className="suite-liens">
            <Link href="/docs/bibliotheques-approuvees">Choisir une bibliothèque, par usage</Link>
            <Link href="/docs/bibliotheque">Les modules de Feron</Link>
          </p>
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

      <section className="avenir" id="avenir">
        <div className="large">
          <div className="avenir-tete">
            <h2>Ce n'est que le commencement.</h2>
            <p>
              Cinq générations de travail avancent en même temps. Aucune n'est terminée. Chaque point est une réalisation
              publiée, chaque carré un critère à remplir. Choisissez une trajectoire.
            </p>
          </div>
          <Trajectoires />
          <p className="suite-liens">
            <Link href="/docs/feuille-de-route">La feuille de route complète</Link>
            <Link href="/docs/vision">La vision</Link>
            <Link href="/docs/mesures">Les mesures, bonnes et mauvaises</Link>
          </p>
        </div>
      </section>

      <section className="section commencer">
        <div className="large commencer-in">
          <div id="installer">
            <h2>Emportez la forge chez vous.</h2>
            <p>
              Gratuit, sous licence MIT. Rien d'autre à installer, et n'importe quel éditeur de texte convient. La{" "}
              <Link href="/docs/version-0-9">{VERSION}</Link> renomme les membres d'une classe dans tout un projet, et{" "}
              <Link href="/docs/ide">Feron IDE</Link> change de branche Git.
            </p>
            <Telecharger />
            <p className="suite-liens">
              <Link href="/docs/demarrer">Lire le guide d'installation</Link>
              <Link href="/docs/nouveautes">Ce que contient la version {VERSION}</Link>
            </p>
          </div>
          <div id="apprendre">
            <h3>Ou apprenez ici, sans rien installer.</h3>
            <ol className="lecons">
              {LECONS.slice(0, 6).map((l) => (
                <li key={l.id}>
                  <Link href={`/visite/${l.id}`}>{l.titre}</Link>
                </li>
              ))}
            </ol>
            <p>
              {LECONS.length} leçons courtes en tout, chacune avec un programme à exécuter et un essai à faire.
            </p>
            <p className="suite-liens">
              <Link href="/docs/premier-projet">Un premier vrai projet</Link>
              <Link href="/docs/erreurs">Lire une erreur</Link>
            </p>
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
            <Link className="bouton contour" href={TELECHARGEMENT}>
              Télécharger Feron
            </Link>
            <a className="bouton contour" href={DEPOT}>
              Contribuer au projet sur GitHub
            </a>
          </div>
        </div>
      </section>
    </div>
  );
}
