import { statSync } from "node:fs";
import { join } from "node:path";
import Image from "next/image";
import Link from "next/link";
import { AileVivante } from "@/components/AileVivante";
import { Bibliotheques } from "@/components/Bibliotheques";
import { Braises } from "@/components/Braises";
import { Chantiers } from "@/components/Chantiers";
import { Console } from "@/components/Console";
import { Coupe } from "@/components/Coupe";
import { Etabli } from "@/components/Etabli";
import { Signe } from "@/components/Logo";
import { Telecharger } from "@/components/Telecharger";
import { Code } from "@/components/Code";
import { DESSINS, source } from "@/lib/dessins";
import { EXEMPLES, NOMBRE_EXEMPLES, PUBLICS } from "@/lib/exemples";
import { executerIci } from "@/lib/feron-construction";
import { cellule } from "./docs/_tableau";
import { GENERATIONS, STATUTS } from "@/lib/generations";
import { DEPOT, TELECHARGEMENT, VERSION } from "@/lib/site";
import { LECONS } from "@/lib/visite";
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

const FACTURE = `fiche Ligne:
    libellé: texte
    quantité: entier
    prix: exact
    toujours montant = quantité * prix

lignes = [
    Ligne("Cahier", 12, exact("1.99")),
    Ligne("Livre", 3, exact("14.90")),
]
toujours total = somme([l.montant pour l dans lignes])

pour l dans lignes:
    afficher(f"{l.libellé} : {l.montant}")
afficher("Total :", total)`;

const INSTRUCTION = "total = 3 * (4 + 1)";
const CALCULS = ["4 + 1", "3 * 5"];

async function repondre(code: string): Promise<string> {
  const { sortie, valeur, erreur } = await executerIci(code);
  if (erreur) throw new Error(`« ${code} » devrait fonctionner : ${erreur.message}`);
  return sortie.trimEnd() || valeur || "rien";
}

export default async function Accueil() {
  const ouvrages = await Promise.all(OUVRAGES.map(async (o) => ({ ...o, sortie: await repondre(o.code) })));
  const premier = await repondre(source(DESSINS[0], DESSINS[0].reglages.map((r) => r.valeur)));
  const exemples = EXEMPLES.flatMap((g) => g.exemples);
  const chantiers = await Promise.all(
    PUBLICS.map(async ({ exemple, ...c }) => {
      const e = exemples.find((x) => x.id === exemple);
      if (!e) throw new Error(`L'exemple « ${exemple} » n'existe pas`);
      return { ...c, sortie: await repondre(e.code) };
    }),
  );
  const facture = await repondre(FACTURE);
  const poids = Math.round(statSync(join(process.cwd(), "public/feron.wasm")).size / 1024);

  return (
    <div className="accueil">
      <section className="hero">
        <AileVivante />
        <div className="large hero-in">
          <div className="hero-texte">
            <h1>Le langage en français qui justifie ses résultats.</h1>
            <p>
              Paie, comptabilité, facturation, stock : un programme Feron explique ses montants, tient ses règles et ne
              laisse rien à moitié fait. Son moteur est écrit en Rust.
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
            <h2>Un calcul que l'on peut relire, puis défendre.</h2>
            <p>
              Un montant finit toujours par être discuté. Feron est fait pour ce moment-là : la règle se lit en français,
              et le programme sait dire d'où vient chaque chiffre.
            </p>
          </div>
          <div className="philo-lecture">
            <div className="philo-programme">
              <Code titre="facture.fe">{FACTURE}</Code>
              <Code langue="texte" titre="Feron répond">
                {facture}
              </Code>
            </div>
            <dl className="raisons">
              <div>
                <dt>
                  <code>pourquoi</code>
                </dt>
                <dd>Le programme remonte ses propres calculs, ligne par ligne, et justifie le résultat.</dd>
              </div>
              <div>
                <dt>
                  <code>toujours</code>
                </dt>
                <dd>Une règle écrite une fois reste vraie. Le total suit les lignes, sans qu'on y pense.</dd>
              </div>
              <div>
                <dt>
                  <code>tout ou rien</code>
                </dt>
                <dd>Si une étape échoue, la mémoire redevient ce qu'elle était. Pas de stock à moitié sorti.</dd>
              </div>
            </dl>
          </div>

          <p className="suite-liens">
            <Link href="/docs/pourquoi">Comment ces trois instructions marchent</Link>
            <Link href="/docs/comparaison">Feron et les autres langages</Link>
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

      <section id="architecture" className="architecture">
        <div className="section">
          <div className="large">
            <div className="archi-tete">
              <h2>Derrière la simplicité, une véritable architecture.</h2>
              <p>
                Feron a son propre interpréteur, écrit en Rust, qui lit, vérifie et exécute chaque instruction. Voici le
                trajet réel de l'une d'elles.
              </p>
            </div>
            <Coupe
              source={INSTRUCTION}
              resultat={await executerIci(INSTRUCTION)}
              calculs={await Promise.all(CALCULS.map(async (c): Promise<[string, string]> => [c, await repondre(c)]))}
              valeur={await repondre(`${INSTRUCTION}\ntotal`)}
              poids={poids}
            />
            <p className="suite-liens">
              <Link href="/technologie">Voir où en est le moteur</Link>
              <Link href="/atelier">Animer un calcul</Link>
            </p>
            <ul className="preuves-moteur">
              <li>
                Vérificateur, débogueur, formateur, modules fournis et paquets : tout cela marche sans Python.
              </li>
              <li>Un noyau en Rust, sans bibliothèque externe ni code « unsafe » : le compilateur le refuse.</li>
              <li>90 000 programmes tirés au hasard à chaque série de tests, pour vérifier qu'aucun ne le fait planter.</li>
              <li>
                Des tests sur Windows, Linux et macOS à chaque changement publié. <a href={DEPOT}>Vérifier dans le code</a>
              </li>
            </ul>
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

      <section className="section" id="apprendre">
        <div className="large">
          <h2 className="titre-long">De votre première instruction à votre premier projet.</h2>
          <div className="apprendre-suite">
            <Link className="bouton" href={`/visite/${LECONS[0].id}`}>
              Commencer la première leçon
            </Link>
            <p>{LECONS.length} leçons courtes, chacune avec un programme à exécuter et un essai à faire.</p>
          </div>
          <p className="suite-liens">
            <Link href="/docs/premier-projet">Un premier vrai projet</Link>
            <Link href="/exemples">{NOMBRE_EXEMPLES} exemples à modifier</Link>
            <Link href="/docs/erreurs">Lire une erreur</Link>
          </p>
        </div>
      </section>

      <section className="section installer" id="installer">
        <div className="large installer-in">
          <div>
            <h2>Emportez la forge chez vous.</h2>
            <p>
              Gratuit, sous licence MIT. Rien d'autre à installer, et n'importe quel éditeur de texte convient.
            </p>
            <p>
              La <Link href="/docs/version-0-9">0.9.0</Link> renomme les membres d'une classe dans tout un projet, et{" "}
              <Link href="/docs/ide">Feron IDE</Link> replie les blocs et change de branche Git.
            </p>
            <Telecharger />
          </div>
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
                    <strong>{cellule(g.titre)}</strong>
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

          <p className="suite-liens">
            <Link href="/docs/feuille-de-route">La feuille de route</Link>
            <Link href="/docs/pourquoi">Un programme qui explique ses résultats</Link>
            <Link href="/docs/mesures">Les mesures, bonnes et mauvaises</Link>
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
