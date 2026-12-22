import Image from "next/image";
import Link from "next/link";
import { AileVivante } from "@/components/AileVivante";
import { Bibliotheques } from "@/components/Bibliotheques";
import { Braises } from "@/components/Braises";
import { Chantiers } from "@/components/Chantiers";
import { Commande } from "@/components/Commande";
import { ErreurVivante, type Cas } from "@/components/ErreurVivante";
import { Forge } from "@/components/Forge";
import { Traduction } from "@/components/Traduction";
import { EXEMPLES, PUBLICS } from "@/lib/exemples";
import { executerIci } from "@/lib/feron-construction";
import { construirePlan } from "@/lib/plan";
import { DEPOT, TELECHARGEMENT, VERSION } from "@/lib/site";
import { DESSINS, source } from "@/lib/dessins";
import { LECONS } from "@/lib/visite";
import "./accueil.css";

// Chaque message affiché est produit par Feron pendant la construction du site.
const ERREURS = [
  { nom: "Faute de frappe", code: 'longeur("Feron")', corrige: 'longueur("Feron")' },
  { nom: "Types", code: '"prix" + 25', corrige: 'afficher("prix", 25)' },
  { nom: "Clé absente", code: '{"pain": 150}["lait"]', corrige: '{"pain": 150}.obtenir("lait", 0)' },
  { nom: "Mot anglais", code: "3 > 2 et True", corrige: "3 > 2 et vrai" },
];

async function examiner(e: (typeof ERREURS)[number]): Promise<Cas> {
  const { erreur } = await executerIci(e.code);
  if (!erreur) throw new Error(`« ${e.code} » devrait donner une erreur`);
  const juste = await executerIci(e.corrige);
  if (juste.erreur) throw new Error(`« ${e.corrige} » devrait fonctionner`);
  return { ...e, ...erreur, reponse: juste.valeur ?? juste.sortie.trimEnd() };
}

export default async function Accueil() {
  const plan = await construirePlan("(2 + 3) * 4", executerIci);
  const cas = await Promise.all(ERREURS.map(examiner));
  const premier = await executerIci(source(DESSINS[0], DESSINS[0].reglages.map((r) => r.valeur)));
  const exemples = EXEMPLES.flatMap((g) => g.exemples);
  const chantiers = await Promise.all(
    PUBLICS.map(async ({ exemple, ...c }) => {
      const e = exemples.find((x) => x.id === exemple);
      const r = e && (await executerIci(e.code));
      if (!r || r.erreur) throw new Error(`L'exemple « ${exemple} » devrait s'exécuter`);
      return { ...c, sortie: r.sortie.trimEnd() };
    }),
  );
  return (
    <div className="accueil">
      <section className="hero">
        <AileVivante />
        <div className="cadre hero-in">
          <div className="hero-texte">
            <h1>Programmez en français.</h1>
            <p>
              Feron est un langage de programmation à la syntaxe proche de Python, avec des mots-clés français. Il
              s'adresse à ceux qui apprennent, à ceux qui enseignent et à ceux qui préfèrent coder dans leur langue.
            </p>
            <div className="actions">
              <a className="bouton" href="#essayer">
                Essayer ici
              </a>
              <a className="bouton contour" href="#installer">
                Installer Feron
              </a>
            </div>
            <p className="version">
              Gratuit, sous licence MIT. <Link href="/docs/nouveautes">Version {VERSION}</Link>
            </p>
          </div>
        </div>
      </section>

      <section className="ouverture" id="essayer">
        <div className="ouverture-in">
          <h2>
            <span>Écrivez en français.</span> <span>Regardez-le naître.</span>
          </h2>
          <Braises depart={premier.sortie} />
        </div>
      </section>

      <section className="section">
        <div className="cadre partage">
          <div>
            <h2>Vous savez déjà le lire.</h2>
            <p>
              « tant que », « si », « retourner » : il ne reste que la logique à apprendre. Et ce que vous apprenez ici
              vous servira en Python.
            </p>
            <p>
              <Link href="/pourquoi">Pourquoi programmer en français</Link>
            </p>
          </div>
          <Traduction />
        </div>
      </section>

      <section className="section voile">
        <div className="cadre">
          <div className="intro">
            <h2>Qu'allez-vous forger ?</h2>
          </div>
          <Chantiers chantiers={chantiers} />
        </div>
      </section>

      <section className="section">
        <div className="cadre partage inverse">
          <ErreurVivante cas={cas} />
          <div>
            <h2>Vous bloquez ? Feron vous montre où.</h2>
            <p>En français, avec la ligne, la colonne et souvent la correction.</p>
            <p>
              <Link href="/docs/erreurs">Apprendre à lire une erreur</Link>
            </p>
          </div>
        </div>
      </section>

      <section className="section marine" id="bibliotheques">
        <div className="cadre">
          <div className="intro">
            <h2>La puissance de Python, avec vos mots.</h2>
            <p>Données, graphiques, sites web, apprentissage automatique : importez et continuez en français.</p>
          </div>
          <Bibliotheques />
          <p className="precision">
            Python est compris dans les versions à télécharger, vous n'avez pas à l'installer. La console de ce site n'importe
            pas de bibliothèques Python.{" "}
            <Link href="/docs/python">Utiliser une bibliothèque</Link>
          </p>
        </div>
      </section>

      <section className="section-forge" aria-label="Comment Feron calcule">
        <Forge plan={plan} mode="defilement">
          <h2>Voyez la machine penser.</h2>
        </Forge>
        <div className="cadre forge-suite">
          <p>
            L'interpréteur est écrit en Rust, et il tourne dans votre navigateur.{" "}
            <Link href="/docs/architecture">Lire l'architecture</Link>
          </p>
          <Link className="bouton contour" href="/atelier">
            Animer votre propre calcul
          </Link>
        </div>
      </section>

      <section className="section">
        <div className="cadre">
          <div className="intro">
            <h2>{LECONS.length} pas, et vous programmez.</h2>
            <p>Des leçons courtes à exécuter sur la page. Aucune connaissance demandée.</p>
          </div>
          <ol className="chemin">
            {LECONS.map((l) => (
              <li key={l.id}>
                <Link href={`/visite/${l.id}`}>{l.titre}</Link>
              </li>
            ))}
          </ol>
          <div className="chemin-suite">
            <Link className="bouton" href={`/visite/${LECONS[0].id}`}>
              Faire le premier pas
            </Link>
            <p>
              <Link href="/exemples">Les exemples</Link> et <Link href="/docs">la documentation</Link>
            </p>
          </div>
        </div>
      </section>

      <section className="section installer" id="installer">
        <div className="cadre installer-in">
          <div>
            <h2>Emportez la forge chez vous.</h2>
            {TELECHARGEMENT ? (
              <>
                <p>Windows, Linux et macOS. Python est compris.</p>
                <div className="actions">
                  <a className="bouton" href={TELECHARGEMENT}>
                    Télécharger Feron {VERSION}
                  </a>
                </div>
              </>
            ) : (
              <p>
                Windows, Linux et macOS. Il faut <a href="https://git-scm.com">Git</a>,{" "}
                <a href="https://rustup.rs">Rust</a> et <a href="https://www.python.org/downloads/">Python</a> ; la
                commande feron se trouve ensuite dans target/feron.
              </p>
            )}
            <p>
              <Link href="/docs/demarrer">Lire le guide d'installation</Link>
            </p>
          </div>
          <div>
            <Commande>
              {(TELECHARGEMENT ? "" : `git clone ${DEPOT}\ncd feron/feron\npython outils/assembler.py\n\n`) +
                "feron nouveau mon-projet\ncd mon-projet\nferon principal.feron"}
            </Commande>
          </div>
        </div>
      </section>

      <section className="section" id="createur">
        <div className="cadre createur">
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
                « Feron vient du latin ferō, porter. Il porte un interpréteur en Rust et les bibliothèques de Python,
                avec des mots que l'on comprend dès la première lecture. »
              </p>
            </blockquote>
            <h3>Winamou Florent</h3>
            <p className="titre">Ingénieur en génie logiciel, NEXUS TECHNOLOGIES</p>
            <p>
              <a href={DEPOT}>Lire le code source sur GitHub</a>
            </p>
          </div>
        </div>
      </section>

      <section className="appel">
        <div className="cadre">
          <h2>À vous de forger.</h2>
          <p>
            Gratuit, sous licence MIT. Feron est jeune (version {VERSION}) : sa syntaxe peut encore changer avant la
            version 1. <Link href="/docs/feuille-de-route">Voir la feuille de route</Link>
          </p>
          <div className="actions">
            <Link className="bouton" href="/console">
              Ouvrir la console
            </Link>
            <a className="bouton contour" href="#essayer">
              Revenir au dessin
            </a>
          </div>
        </div>
      </section>
    </div>
  );
}
