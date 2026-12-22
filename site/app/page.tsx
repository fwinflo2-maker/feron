import Image from "next/image";
import Link from "next/link";
import { AileVivante } from "@/components/AileVivante";
import { Bibliotheques } from "@/components/Bibliotheques";
import { Commande } from "@/components/Commande";
import { Console } from "@/components/Console";
import { ErreurVivante, type Cas } from "@/components/ErreurVivante";
import { Forge } from "@/components/Forge";
import { QUESTIONS } from "@/components/Questions";
import { Programme } from "@/components/Programme";
import { Traduction } from "@/components/Traduction";
import { EXEMPLES, NOMBRE_EXEMPLES, PUBLICS } from "@/lib/exemples";
import { executerIci } from "@/lib/feron-construction";
import { construirePlan } from "@/lib/plan";
import { DEPOT, DOCS, TELECHARGEMENT, VERSION } from "@/lib/site";
import { LECONS } from "@/lib/visite";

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
  const langage = DOCS.filter((d) => d.groupe === "Langage");
  return (
    <>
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
        <div className="cadre hero-console" id="essayer">
          <Console simple lignes={11} />
          <p className="hero-note">
            Modifiez le programme, puis exécutez-le. Tout se passe dans votre navigateur, sans compte ni installation.
          </p>
        </div>
      </section>

      <section className="section">
        <div className="cadre partage">
          <div>
            <h2>Pourquoi programmer en français ?</h2>
            <p>
              Un débutant qui lit « while » apprend deux choses à la fois : ce qu'est une boucle, et ce que veut dire ce
              mot anglais. S'il lit « tant que », il ne lui reste que la boucle à comprendre.
            </p>
            <p>
              Les idées, elles, ne changent pas. Indentation, fonctions, listes, classes : le même programme s'écrit de
              la même façon en Python. Ce que vous apprenez ici vous servira là-bas.
            </p>
            <p>
              <Link href="/pourquoi">Lire toutes les raisons, et les limites</Link>
            </p>
          </div>
          <Traduction />
        </div>
      </section>

      <section className="section voile">
        <div className="cadre">
          <div className="intro">
            <h2>Cinq personnes, cinq programmes.</h2>
          </div>
          <ul className="publics">
            {PUBLICS.map((v) => (
              <li key={v.id}>
                <strong>{v.qui}</strong>
                <div>
                  <h3>{v.cas}</h3>
                  <p>{v.texte}</p>
                </div>
                <Link href={`/pourquoi#${v.id}`}>Voir le programme</Link>
              </li>
            ))}
          </ul>
        </div>
      </section>

      <section className="section">
        <div className="cadre">
          <div className="intro">
            <h2>Un programme complet, commenté.</h2>
            <p>
              Une petite boutique, avec son stock, ses ventes et sa caisse. Le programme tient dans deux fichiers, et
              le résultat affiché en bas est le vrai.
            </p>
          </div>
          <Programme />
          <p className="apres-programme">
            <Link href="/exemples#boutique">Exécuter une version de ce programme</Link>
            <Link href="/exemples">Voir les {NOMBRE_EXEMPLES} exemples</Link>
          </p>
        </div>
      </section>

      <section className="section voile">
        <div className="cadre partage inverse">
          <ErreurVivante cas={cas} />
          <div>
            <h2>Les erreurs sont en français, elles aussi.</h2>
            <p>
              Chaque message dit ce qui bloque et donne la ligne et la colonne. Quand Feron reconnaît le problème, il
              propose une correction.
            </p>
            <p>
              <Link href="/docs/erreurs">Apprendre à lire une erreur</Link>
            </p>
          </div>
        </div>
      </section>

      <section className="section marine" id="bibliotheques">
        <div className="cadre">
          <div className="intro">
            <h2>Les bibliothèques de Python, depuis Feron.</h2>
            <p>
              Une bibliothèque installée pour Python s'importe dans un programme Feron. Ses fonctions gardent leur nom
              d'origine, le reste s'écrit en français. Déjà essayées avec Feron : NumPy, pandas, Matplotlib,
              scikit-learn, TensorFlow, Flask, Requests, sqlite3 et asyncio.
            </p>
          </div>
          <Bibliotheques />
          <p className="precision">
            Il faut Python 3.9 ou plus récent sur votre ordinateur. Sans Python, Feron fonctionne avec ses propres
            fonctions. La console de ce site n'importe pas de bibliothèques Python.{" "}
            <Link href="/docs/python">Utiliser une bibliothèque</Link>
          </p>
        </div>
      </section>

      <section className="section" id="installer">
        <div className="cadre">
          <div className="intro">
            <h2>Installer Feron.</h2>
            <p>Feron s'utilise dans un terminal, sous Windows, Linux et macOS.</p>
          </div>
          <ol className="installation">
            {TELECHARGEMENT ? (
              <li>
                <div>
                  <h3>Téléchargez Feron</h3>
                  <p>
                    Sous Windows, lancez l'installateur de la <a href={TELECHARGEMENT}>page de téléchargement</a>. Sous Linux et macOS, décompressez
                    l'archive de votre système. Python est compris dans tous les cas.
                  </p>
                </div>
                <Commande>feron --version</Commande>
              </li>
            ) : (
              <li>
                <div>
                  <h3>Compilez Feron</h3>
                  <p>
                    Il faut <a href="https://git-scm.com">Git</a>, <a href="https://rustup.rs">Rust</a> et{" "}
                    <a href="https://www.python.org/downloads/">Python</a>. La commande feron se trouve ensuite dans le
                    dossier target/feron.
                  </p>
                </div>
                <Commande>{`git clone ${DEPOT}\ncd feron/feron\npython outils/assembler.py`}</Commande>
              </li>
            )}
            <li>
              <div>
                <h3>Créez un projet</h3>
                <p>Feron prépare un dossier avec un premier programme, principal.feron.</p>
              </div>
              <Commande>{"feron nouveau mon-projet\ncd mon-projet"}</Commande>
            </li>
            <li>
              <div>
                <h3>Exécutez le programme</h3>
                <p>Il affiche un message. Modifiez-le ensuite avec l'éditeur de votre choix.</p>
              </div>
              <Commande>feron principal.feron</Commande>
            </li>
            <li>
              <div>
                <h3>Ajoutez des bibliothèques Python</h3>
                <p>Facultatif. Elles s'installent dans le projet, et leurs noms sont notés dans dependances.txt.</p>
              </div>
              <Commande>feron installer pandas matplotlib</Commande>
            </li>
          </ol>
          <p className="precision">
            <Link href="/docs/demarrer">Lire le guide d'installation</Link>
          </p>
        </div>
      </section>

      <section className="section voile">
        <div className="cadre">
          <div className="intro">
            <h2>Apprendre Feron.</h2>
          </div>
          <div className="apprendre">
            <div>
              <h3>La visite guidée</h3>
              <p>
                {LECONS.length} leçons courtes, dans l'ordre. Chacune contient un programme à modifier et à exécuter sur
                la page. Aucune connaissance n'est demandée.
              </p>
              <ol className="lecons">
                {LECONS.map((l) => (
                  <li key={l.id}>
                    <Link href={`/visite/${l.id}`}>{l.titre}</Link>
                  </li>
                ))}
              </ol>
              <Link className="bouton" href="/visite">
                Commencer la visite
              </Link>
            </div>
            <div>
              <h3>La documentation</h3>
              <p>
                Chaque élément du langage, avec des exemples à exécuter. <Link href="/docs">Ouvrir la documentation</Link>
              </p>
              <ul className="renvois">
                {langage.map((d) => (
                  <li key={d.href}>
                    <Link href={d.href}>{d.titre}</Link>
                  </li>
                ))}
              </ul>
              <h3>Les exemples</h3>
              <p>{NOMBRE_EXEMPLES} programmes à exécuter et à transformer.</p>
              <ul className="renvois">
                {EXEMPLES.map(({ groupe, exemples }) => (
                  <li key={groupe}>
                    <Link href={`/exemples#${exemples[0].id}`}>{groupe}</Link>
                  </li>
                ))}
              </ul>
            </div>
          </div>
        </div>
      </section>

      <section className="section-forge" aria-label="Comment Feron calcule">
        <Forge plan={plan} mode="defilement">
          <h2>Comment Feron calcule.</h2>
        </Forge>
        <div className="cadre forge-suite">
          <p>
            L'interpréteur est écrit en Rust. Le même code, compilé en WebAssembly, fait tourner les consoles de ce
            site. <Link href="/docs/architecture">Lire l'architecture</Link>
          </p>
          <Link className="bouton contour" href="/atelier">
            Animer votre propre calcul
          </Link>
        </div>
      </section>

      <section className="section">
        <div className="cadre">
          <div className="intro">
            <h2>Où en est Feron.</h2>
            <p>
              Le langage est jeune et avance par petites versions. Avant la version 1, sa syntaxe peut encore changer.
            </p>
          </div>
          <div className="avancement">
            <div>
              <h3>Disponible dans la version {VERSION}</h3>
              <ul>
                <li>Fonctions, classes, héritage et modules</li>
                <li>Listes, dictionnaires, tranches et compréhensions</li>
                <li>Textes formatés</li>
                <li>Erreurs rattrapées selon leur type</li>
                <li>Bibliothèques Python et fonctions asynchrones</li>
              </ul>
            </div>
            <div>
              <h3>Les limites actuelles</h3>
              <ul>
                <li>Pas de mesure de vitesse publiée : aucun gain n'est promis</li>
                <li>Pas de générateurs, que Python écrit avec yield</li>
                <li>Pas de bibliothèques Python dans la console du site</li>
              </ul>
              <p>
                <Link href="/docs/feuille-de-route">Consulter la feuille de route</Link>
              </p>
            </div>
          </div>
        </div>
      </section>

      <section className="section voile">
        <div className="cadre partage questions">
          <div>
            <h2>Avant de vous lancer.</h2>
            <p>
              <Link href="/pourquoi#questions">Lire les autres questions</Link>
            </p>
          </div>
          <dl>
            {QUESTIONS.slice(0, 4).map((q) => (
              <div key={q.question}>
                <dt>{q.question}</dt>
                <dd>{q.reponse}</dd>
              </div>
            ))}
          </dl>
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
            <h2>Winamou Florent</h2>
            <p className="titre">Ingénieur en génie logiciel, NEXUS TECHNOLOGIES</p>
            <p>
              Créateur de Feron. Le nom vient du latin « ferō », porter : le langage porte ensemble un interpréteur
              écrit en Rust et les bibliothèques de Python, avec des mots que l'on comprend dès la première lecture.
            </p>
            <p>
              <a href={DEPOT}>Lire le code source sur GitHub</a>
            </p>
          </div>
        </div>
      </section>
    </>
  );
}
