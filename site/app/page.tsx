import { statSync } from "node:fs";
import { join } from "node:path";
import Image from "next/image";
import Link from "next/link";
import { AileVivante } from "@/components/AileVivante";
import { Bibliotheques } from "@/components/Bibliotheques";
import { Braises } from "@/components/Braises";
import { Bulletin } from "@/components/Bulletin";
import { Console } from "@/components/Console";
import { Couverture } from "@/components/Couverture";
import { Emplois } from "@/components/Emplois";
import { Etabli } from "@/components/Etabli";
import { Graphe } from "@/components/Graphe";
import { Lecture } from "@/components/Lecture";
import { Machine } from "@/components/Machine";
import { PagesAtlas } from "@/components/PagesAtlas";
import { Recit } from "@/components/Recit";
import { Mots, Nom } from "@/components/Titre";
import { Traits } from "@/components/Traits";
import { Signe } from "@/components/Logo";
import { Moteur } from "@/components/Moteur";
import { Remontee } from "@/components/Remontee";
import { Scene3D } from "@/components/Scene3D";
import { Telecharger } from "@/components/Telecharger";
import { Toujours } from "@/components/Toujours";
import { ToutOuRien } from "@/components/ToutOuRien";
import { Trajectoires } from "@/components/Trajectoires";
import { EN_RELIEF } from "@/lib/atlas";
import { bulletin, COMMANDE, commande, paie, PAIE, PANIER, panier, remise, SALAIRE, suivi } from "@/lib/capacites";
import { COUVERTURE } from "@/lib/couverture";
import { DESSINS, source } from "@/lib/dessins";
import { EMPLOIS } from "@/lib/emplois";
import { NOMBRE_EXEMPLES } from "@/lib/exemples";
import { executerIci } from "@/lib/feron-construction";
import { GENERATIONS } from "@/lib/generations";
import { tracer } from "@/lib/moteur";
import { HEURES } from "@/lib/scenes";
import { DEPOT, TELECHARGEMENT, VERSION } from "@/lib/site";
import { LECONS } from "@/lib/visite";
import { Tableau } from "./docs/_tableau";
import "./accueil.css";
import "./immersif.css";
import "./couverture.css";
import "./atlas.css";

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
    "Savoir d'où vient un montant",
    "`pourquoi net` : l'explication s'écrit toute seule, en français",
    "Suivre le calcul soi-même dans un débogueur, ou rédiger l'explication",
  ],
  [
    "Un total toujours à jour",
    "`toujours total = …` devant une variable ordinaire",
    "Écrire une propriété dans une classe, ou penser à recalculer",
  ],
  [
    "Une commande refusée qui ne laisse pas de trace",
    "`tout ou rien` : stock, listes et objets reviennent comme avant",
    "Tout vérifier avant de toucher à quoi que ce soit, à chaque opération",
  ],
  [
    "Un montant juste au centime",
    '`exact("19.90")`, compris dans le langage. Aucun arrondi sans votre accord',
    "Un module à importer en Python, des centimes à compter en JavaScript",
  ],
  [
    "Un programme que tout le service peut relire",
    "Les mots, les erreurs et la documentation sont en français",
    "Des mots en anglais, et le plus souvent des erreurs aussi",
  ],
];

const CHAPITRES = [
  { id: "decouvrir", nom: "Découvrir" },
  { id: "couverture", nom: "Ce que Feron couvre" },
  { id: "atlas", nom: "Atlas" },
  { id: "ide", nom: "Feron IDE" },
  { id: "instructions", nom: "Le langage" },
  { id: "essayer", nom: "Essayer" },
  { id: "applications", nom: "Applications" },
  { id: "bibliotheques", nom: "Bibliothèques" },
  { id: "architecture", nom: "Fonctionnement" },
  { id: "avenir", nom: "Avancement" },
  { id: "commencer", nom: "Commencer" },
];

// Une bibliothèque connue par langage, avec la ligne qui l'importe.
const SEPT = [
  ["Python", "importer numpy"],
  ["JavaScript", "importer lodash depuis javascript"],
  ["Java", "importer ArrayList depuis java.util"],
  ["PHP", "importer Carbon depuis php.Carbon"],
  ["Ruby", "importer JSON depuis ruby"],
  ["C#", "importer StringBuilder depuis csharp.System.Text"],
  ["C", "importer sqlite3 depuis c"],
];

const CRITERES = GENERATIONS.flatMap((g) => g.criteres);
const REMPLIS = CRITERES.filter((c) => c.etat === "rempli").length;

const INSTRUCTIONS = ["total = 3 * (4 + 1)", "admis = 14 >= 10 et non faux", 'phrase = "Fer" + "on" * 3'];

async function repondre(code: string): Promise<string> {
  const { sortie, valeur, erreur } = await executerIci(code);
  if (erreur) throw new Error(`« ${code} » devrait fonctionner : ${erreur.message}`);
  return sortie.trimEnd() || valeur || "rien";
}

const GENRES = [
  {
    titre: "Tableaux de bord",
    texte: "Les ventes, les montants à encaisser et les dernières commandes, en chiffres, en courbes et en tableaux.",
    image: "gestion-sombre.webp",
    largeur: 1120,
    hauteur: 740,
    alt: "Application de gestion en thème sombre : trois indicateurs, la courbe des ventes par mois et les dernières commandes.",
  },
  {
    titre: "Gestion et saisie",
    texte: "Fiches clients, formulaires vérifiés et recherche. Ici, une fiche « Nouveau client » en cours de dessin.",
    image: "concepteur-client.webp",
    largeur: 1180,
    hauteur: 760,
    alt: "Un formulaire « Nouveau client », avec un nom, un téléphone et un bouton, en cours de dessin.",
  },
  {
    titre: "Outils et réglages",
    texte: "Boutons, curseurs, cases à cocher et dialogues, dans quatre thèmes.",
    image: "galerie.webp",
    largeur: 1060,
    hauteur: 720,
    alt: "Galerie des composants : boutons, curseur, barre de progression, champs, cases à cocher et dialogue.",
  },
  {
    titre: "Outils de création",
    texte: "Le concepteur visuel de Feron est lui-même un programme Feron : on pose les éléments, il écrit le code.",
    image: "concepteur.webp",
    largeur: 1180,
    hauteur: 760,
    alt: "Le concepteur : la liste des éléments à gauche, la page au centre, les réglages de l'élément choisi à droite.",
  },
];

export default async function Accueil() {
  const ouvrages = await Promise.all(
    OUVRAGES.map(async (o) => {
      const r = await executerIci(o.code);
      return {
        ...o,
        sortie: await repondre(o.code),
        jetons: r.jetons?.filter((j) => j.f !== "structure").length ?? 0,
        arbres: r.arbres?.length ?? 0,
      };
    }),
  );
  const premier = await repondre(source(DESSINS[0], DESSINS[0].reglages.map((r) => r.valeur)));
  const emplois = await Promise.all(
    EMPLOIS.map(async (e) => ({
      ...e,
      essais: await Promise.all(e.essais.map(async (x) => ({ ...x, sortie: await repondre(x.code) }))),
    })),
  );
  const reponses = Object.fromEntries(
    await Promise.all(COUVERTURE.filter((c) => c.ici).map(async (c) => [c.id, await repondre(c.code)] as const)),
  );
  const trajets = await Promise.all(INSTRUCTIONS.map((i) => tracer(i, executerIci)));
  const poids = Math.round(statSync(join(process.cwd(), "public/feron.wasm")).size / 1024);

  return (
    <div className="accueil">
      <Recit chapitres={CHAPITRES} />
      <section className="hero" id="decouvrir">
        <div className="hero-ciel" aria-hidden="true">
          <i className="hero-sol" />
          <i className="hero-halo" />
        </div>
        <AileVivante />
        <div className="large hero-in">
          <div className="hero-texte">
            <Nom />
            <h1>
              <span className="h1-regle">
                <Mots texte="Écrivez en français." />
              </span>{" "}
              <span className="h1-preuve">
                <Mots texte="Calculez, dessinez, publiez." rang={3} />
              </span>
            </h1>
            <p>
              Un langage qui explique ses résultats, un cadre web avec de la 3D, un éditeur complet et les bibliothèques de sept
              langages. Son moteur, écrit en Rust, tourne déjà dans cette page.
            </p>
            <div className="actions">
              <Link className="bouton" data-aimant="" href="/console">
                Ouvrir la console
              </Link>
              <Link className="bouton contour" data-aimant="" href={TELECHARGEMENT}>
                Télécharger
              </Link>
              <Link className="hero-lien" href="/docs">
                Lire la documentation
              </Link>
            </div>
            <p className="hero-batir">
              Nouveau dans la {VERSION} : <Link href="/atlas">Atlas et ses sites en 3D</Link>, <Link href="#ide">Feron IDE</Link>,{" "}
              <Link href="/docs/autres-langages">les autres langages</Link>. <Link href="/docs/version-0-14">Tout voir</Link>
            </p>
          </div>
        </div>
        <Etabli ouvrages={ouvrages} />
      </section>

      <section className="couverture" id="couverture">
        <div className="large couv-tete">
          <h2 data-revele="titre">Ce n'est que le commencement.</h2>
          <p>Et voici déjà ce que Feron couvre : six chapitres, du premier calcul au site en ligne. Chaque réponse est vraie.</p>
        </div>
        <Couverture reponses={reponses} />
      </section>

      <section className="atlas-accueil" id="atlas">
        <Scene3D id="quartier" alt="Une maquette de quartier en 3D : quatre immeubles, des arbres et une lagune." depart={2} choix={HEURES}>
          <h2>Avec Atlas, vos pages prennent du relief.</h2>
        </Scene3D>
        <div className="large atlas-suite">
          <p>
            Cette maquette est un site écrit en Feron, avec Atlas, son cadre web. Changez l'heure, tirez pour tourner. Le voici en
            entier, avec deux autres sites en relief. Ouvrez une page pour la lire de haut en bas.
          </p>
          <PagesAtlas sites={EN_RELIEF} />
          <p className="suite-liens">
            <Link href="/atlas#sites">Voir les sept sites</Link>
            <Link href="/docs/atlas">Créer son premier site</Link>
          </p>
        </div>
      </section>

      <section className="section atelier-ide" id="ide">
        <div className="large">
          <div className="ide-tete">
            <h2 data-revele="titre">Dessinez la fenêtre. Le programme s'écrit.</h2>
            <p>
              Dans Feron IDE, on pose un bouton à la souris et on choisit ce qu'il fait. Le code, à côté, reste du Feron ordinaire :
              on le relit, on le change, le dessin suit.
            </p>
          </div>
          <div className="ide-scene">
            <Image
              className="ide-dessin"
              src="/ecran/ide-libre.png"
              alt="Le mode dessin de Feron IDE : une fiche « Nouveau client », le bouton Enregistrer choisi, et les actions proposées pour lui."
              width={1280}
              height={800}
              sizes="(max-width: 1000px) 92vw, 66vw"
            />
            <Image
              className="ide-magasin"
              src="/ecran/ide-vscode-magasin.webp"
              alt="Feron IDE et son magasin d'extensions, ouvert à côté de l'accueil « Qu'allez-vous créer ? »."
              width={1600}
              height={601}
              sizes="(max-width: 1000px) 92vw, 56vw"
            />
          </div>
          <div className="ide-editions">
            <div>
              <h3>Feron IDE</h3>
              <p>
                Bâti sur la base ouverte de VS Code, sous Windows, macOS et Linux. Extensions d'Open VSX, terminal, débogueur, Git, et
                l'aperçu d'un site Atlas à côté du code. Feron, Python et Atlas sont dedans.
              </p>
            </div>
            <div>
              <h3>Feron IDE léger</h3>
              <p>
                Écrit en Rust, pour Windows, il se télécharge en une vingtaine de mégaoctets. C'est lui qui porte le mode dessin. Il
                reçoit les thèmes et les extraits de code d'Open VSX.
              </p>
            </div>
          </div>
          <p className="suite-liens">
            <Link href="/docs/ide">Découvrir les deux éditions</Link>
            <Link href="/telecharger#feron-ide">Télécharger Feron IDE</Link>
          </p>
        </div>
      </section>

      <section className="instructions" id="instructions">
        <div className="large">
          <header className="instructions-tete">
            <h2 data-revele="titre">Trois instructions qui changent ce qu'un programme sait faire.</h2>
            <p>
              Elles font partie du langage, sans bibliothèque à ajouter. Bougez les curseurs : le vrai moteur refait le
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
            <Graphe depart={await repondre(panier(PANIER))} />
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
          <article className="acte" id="instruction-ensemble">
            <header>
              <h3>Ensemble</h3>
              <p>Un bulletin qui se calcule, se protège et se justifie. Demandez une avance trop grande.</p>
            </header>
            <Bulletin depart={await repondre(bulletin(SALAIRE))} />
          </article>
          <dl className="trio">
            <div>
              <dt>Des raisons, pas seulement des calculs</dt>
              <dd>
                <code>parce que</code> rattache un motif, une règle, un auteur, une date. Ce que personne n'a justifié est annoncé.
              </dd>
            </div>
            <div>
              <dt>Le seul calcul nécessaire</dt>
              <dd>Une donnée change : les formules qui la lisent se refont, les autres gardent leur résultat.</dd>
            </div>
            <div>
              <dt>Jusque dans la base de données</dt>
              <dd>SQLite, PostgreSQL, MariaDB et MySQL valident ou annulent avec le bloc. Un paiement attend que tout soit validé.</dd>
            </div>
          </dl>
          <p className="suite-liens">
            <Link href="/docs/pourquoi">Leurs règles et leurs limites</Link>
          </p>
        </div>
      </section>

      <section className="section philosophie" id="philosophie">
        <div className="large">
          <div className="philo-tete">
            <h2 data-revele="titre">Un calcul que l'on peut relire, puis défendre.</h2>
            <p>
              Un montant finit toujours par être discuté. La personne qui connaît la règle n'est pas toujours celle qui
              programme. Dans Feron, elles lisent le même texte. Changez le client ou le montant : la phrase et les lignes
              suivies s'éclairent ensemble.
            </p>
          </div>
          <Traits />
          <Lecture depart={await repondre(remise("école", 240))} />
          <p className="suite-liens">
            <Link href="/pourquoi">Pourquoi un langage de plus</Link>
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

      <section className="section applications" id="applications">
        <div className="large">
          <div className="eco-tete">
            <h2 data-revele="titre">Des applications à fenêtres, écrites en Feron.</h2>
            <p>
              Feron UI, sa bibliothèque d'interface, dessine boutons, champs, tableaux et graphiques. Voici des genres
              d'applications, avec les images de programmes réels.
            </p>
          </div>
          <figure className="genre-phare" data-revele="">
            <Image
              src="/ecran/pilotage.png"
              alt="Centre de pilotage sombre : quatre indicateurs, la courbe du trafic sur 24 heures, la santé des services, les livraisons de la semaine et les derniers événements."
              width={1280}
              height={832}
              sizes="(max-width: 1400px) 92vw, 1320px"
            />
            <figcaption>
              <h3>Centre de pilotage</h3>
              <p>Indicateurs, trafic sur 24 heures, santé des services et journal des événements, sur un fond sombre.</p>
            </figcaption>
          </figure>
          <ul className="genres">
            {GENRES.map((g, i) => (
              <li key={g.titre} data-revele="" style={{ "--i": i % 2 } as React.CSSProperties}>
                <figure>
                  <Image src={`/ecran/${g.image}`} alt={g.alt} width={g.largeur} height={g.hauteur} sizes="(max-width: 800px) 90vw, 600px" />
                  <figcaption>
                    <h3>{g.titre}</h3>
                    <p>{g.texte}</p>
                  </figcaption>
                </figure>
              </li>
            ))}
          </ul>
          <p className="genres-note">
            Feron UI fonctionne sous Windows et reste expérimental. Les données montrées sont inventées.
          </p>
          <p className="suite-liens">
            <Link href="/docs/feron-ui">Écrire sa première fenêtre</Link>
            <Link href="/docs/concepteur">La dessiner à la souris</Link>
          </p>
        </div>
      </section>

      <section className="section marine" id="bibliotheques">
        <div className="large">
          <div className="eco-tete">
            <h2 data-revele="titre">Sept langages apportent leurs bibliothèques.</h2>
            <p>
              Feron a ses propres modules, en français. Quand il en faut plus, il importe une bibliothèque d'un autre langage, toujours
              avec la même écriture. Pour Python, tout est dans le téléchargement.
            </p>
          </div>
          <ul className="sept" data-revele="">
            {SEPT.map(([langage, ligne]) => (
              <li key={langage}>
                <strong>{langage}</strong>
                <code>{ligne}</code>
              </li>
            ))}
          </ul>
          <Bibliotheques />
          <p className="suite-liens">
            <Link href="/docs/autres-langages">Importer depuis un autre langage</Link>
            <Link href="/docs/bibliotheques-approuvees">Trouver la bibliothèque qu'il vous faut</Link>
            <Link href="/docs/bibliotheque">Les modules de Feron</Link>
          </p>
        </div>
      </section>

      <section className="section capacites" id="capacites">
        <div className="large">
          <h2 data-revele="titre">Ils avaient une question. Le programme répond.</h2>
          <Emplois emplois={emplois} />
          <p className="suite-liens">
            <Link href="/exemples">Parcourir les {NOMBRE_EXEMPLES} exemples</Link>
            <Link href="/construire">Créer, vérifier et partager un projet</Link>
          </p>
        </div>
      </section>

      <section className="section comparer" id="comparaison">
        <div className="large">
          <div className="philo-tete">
            <h2 data-revele="titre">Ailleurs, on l'écrit. En Feron, on le demande.</h2>
            <p>
              Expliquer un montant, tenir une règle, annuler une opération : beaucoup de programmes de gestion en ont besoin.
              Feron en a fait des mots du langage.
            </p>
          </div>
          <Tableau titres={["Ce que vous voulez", "Avec Feron", "Avec un autre langage"]} lignes={BESOINS} />
          <div className="comparer-suite">
            <p>
              Feron a ses propres bibliothèques : dates, fichiers, réseau, interfaces avec Feron UI. Vos paquets NumPy ou
              pandas s'importent aussi.
            </p>
            <div className="actions">
              <Link className="bouton" href="/console">
                Essayer maintenant
              </Link>
              <Link className="bouton contour sur-blanc" href={TELECHARGEMENT}>
                Télécharger Feron
              </Link>
            </div>
          </div>
          <p className="suite-liens">
            <Link href="/docs/comparaison">Le même programme en trois langages</Link>
            <Link href="/docs/depuis-python">Venir de Python</Link>
          </p>
        </div>
      </section>

      <section className="section architecture" id="architecture">
        <div className="large">
          <div className="archi-tete">
            <h2 data-revele="titre">Suivez une instruction dans le moteur.</h2>
            <p>
              Feron a son propre interpréteur, écrit en Rust. Il lit, vérifie et exécute chaque ligne. Voici le trajet réel de
              l'une d'elles.
            </p>
          </div>
          <Moteur trajets={trajets} />

        </div>
      </section>

      <section className="section technologie" id="technologie">
        <div className="large">
          <div className="archi-tete">
            <h2 data-revele="titre">Cinq étages, un seul moteur.</h2>
            <p>
              Chaque nom ci-dessous est un fichier de l'interpréteur, écrit en Rust. Rien n'est schématisé pour la
              présentation : le code est public.
            </p>
          </div>
          <Machine />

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
                  Compilé en WebAssembly : {poids} Ko.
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

      <section className="manifeste" id="createur">
        <figure className="large manifeste-in">
          <blockquote>
            <p className="manifeste-amorce" data-revele="">
              Le français ne sert pas qu'à lire la technique, il peut l'écrire. Feron part d'une langue parlée sur cinq
              continents pour proposer au monde une exigence :
            </p>
            <p className="manifeste-exigence" data-revele="">
              aucun résultat sans explication.
            </p>
          </blockquote>
          <figcaption>
            <Image src="/winamou-florent.webp" alt="Portrait de Winamou Florent" width={800} height={890} sizes="112px" />
            <div>
              <h3>Winamou Florent</h3>
              <p>Ingénieur en génie logiciel</p>
            </div>
          </figcaption>
        </figure>
      </section>

      <section className="avenir" id="avenir">
        <div className="large">
          <div className="avenir-tete couv-bilan">
            <h3>
              {REMPLIS} <small>critères sur {CRITERES.length}</small>
            </h3>
            <div>
              <h2 data-revele="titre">Où en est la promesse.</h2>
              <p>
                Cinq générations de travail, et pour chacune des critères écrits à l'avance. Un point est une réalisation publiée, un
                carré un critère. Ceux qui restent demandent d'autres personnes que son auteur, ou la version 1.
              </p>
            </div>
          </div>
          <Trajectoires />
          <p className="suite-liens">
            <Link href="/docs/feuille-de-route">La feuille de route complète</Link>
            <Link href="/docs/vision">La vision</Link>
            <Link href="/docs/mesures">Les mesures de vitesse</Link>
          </p>
        </div>
      </section>

      <section className="section commencer" id="commencer">
        <div className="large commencer-in">
          <div id="installer">
            <h2>Emportez la forge chez vous.</h2>
            <p>
              Gratuit, sous licence MIT. La <Link href="/docs/version-0-14">{VERSION}</Link> réunit le langage, Atlas et les
              outils. Rien d'autre à installer pour commencer.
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
        <p className="rejoindre-nom" aria-hidden="true">
          FERON
        </p>
        <div className="large">
          <h2>
            <span>Le code change de langage.</span> <span>La vision change d'échelle.</span>
          </h2>
          <p>
            Feron est libre et ouvert à tous, francophones ou non. Il avancera avec celles et ceux qui l'essaient,
            l'enseignent et l'écrivent.
          </p>
          <div className="actions">
            <Link className="bouton" data-aimant="" href="/console">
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
