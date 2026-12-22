import Image from "next/image";
import Link from "next/link";
import { AileVivante } from "@/components/AileVivante";
import { Architecture } from "@/components/Architecture";
import { Console } from "@/components/Console";
import { ErreurVivante, type Cas } from "@/components/ErreurVivante";
import { Forge } from "@/components/Forge";
import { Traduction } from "@/components/Traduction";
import { executerIci } from "@/lib/feron-construction";
import { construirePlan } from "@/lib/plan";
import { PHASES, phasesFaites, VERSION } from "@/lib/site";

// Chaque message affiché est produit par Feron pendant la construction du site.
const ERREURS = [
  { nom: "Types", code: '"prix" + 25', corrige: 'afficher("prix", 25)' },
  { nom: "Parenthèse", code: "afficher(2 + 3", corrige: "afficher(2 + 3)" },
  { nom: "Clé absente", code: '{"pain": 150}["lait"]', corrige: '{"pain": 150}.obtenir("lait", 0)' },
  { nom: "Vocabulaire", code: "3 > 2 et True", corrige: "3 > 2 et vrai" },
];

async function examiner(e: (typeof ERREURS)[number]): Promise<Cas> {
  const { erreur } = await executerIci(e.code);
  if (!erreur) throw new Error(`« ${e.code} » devrait donner une erreur`);
  const juste = await executerIci(e.corrige);
  if (juste.erreur) throw new Error(`« ${e.corrige} » devrait fonctionner`);
  return { ...e, ...erreur, reponse: juste.valeur ?? juste.sortie.trimEnd() };
}

export default async function Accueil() {
  const plan = await construirePlan("(2 + 3) * 4 > 15", executerIci);
  const cas = await Promise.all(ERREURS.map(examiner));
  return (
    <>
      <section className="hero">
        <AileVivante />
        <div className="cadre hero-in">
          <div className="hero-texte">
            <h1>Programmez en français.</h1>
            <p>
              Feron reprend la simplicité de Python avec des mots-clés français. Son interpréteur est écrit en Rust,
              et il tourne ici, dans votre navigateur.
            </p>
            <div className="actions">
              <Link className="bouton" href="/visite">
                Suivre la visite guidée
              </Link>
              <Link className="bouton contour" href="/docs">
                Lire la documentation
              </Link>
            </div>
            <p className="version">
              <Link href="/docs/nouveautes">Version {VERSION}</Link>, {phasesFaites()} phases franchies sur quatre.
            </p>
          </div>
        </div>
        <div className="cadre hero-console">
          <Console />
        </div>
      </section>

      <section className="section-forge" aria-label="Le fonctionnement de Feron en images">
        <Forge plan={plan} mode="defilement">
          <h2>Regardez Feron réfléchir.</h2>
        </Forge>
        <div className="cadre forge-suite">
          <p>À votre tour : l'atelier anime n'importe quelle expression, avec les vraies valeurs de l'interpréteur.</p>
          <Link className="bouton contour" href="/atelier">
            Ouvrir l'atelier
          </Link>
        </div>
      </section>

      <section className="section">
        <div className="cadre partage">
          <div>
            <h2>Vous connaissez Python ? Vous lisez déjà Feron.</h2>
            <p>
              Même indentation, mêmes priorités, pas d'accolades ni de points-virgules. Seuls les mots changent, et ils
              se lisent comme une phrase.
            </p>
            <p>
              Les trois premiers programmes s'exécutent tels quels dans la <Link href="/console">console</Link>. Le
              dernier attend la phase 3 et son pont vers NumPy.
            </p>
            <p>
              <Link href="/docs/depuis-python">Venir de Python</Link>
            </p>
          </div>
          <Traduction />
        </div>
      </section>

      <section className="section voile">
        <div className="cadre partage">
          <div>
            <h2>Une erreur dit où, quoi et comment corriger.</h2>
            <p>
              Chaque message donne la ligne, la colonne et, quand c'est possible, une aide. Un programme invalide
              n'interrompt jamais l'interpréteur : il signale le problème et s'arrête proprement.
            </p>
            <p>
              <Link href="/docs/erreurs">Apprendre à lire une erreur</Link>
            </p>
          </div>
          <ErreurVivante cas={cas} />
        </div>
      </section>

      <section className="section">
        <div className="cadre">
          <div className="intro">
            <h2>Rust exécute, Python apporte ses bibliothèques.</h2>
            <p>
              Le code traverse cinq étapes écrites en Rust. L'évaluateur atteindra Python par un seul passage, le
              pont PyO3, pour utiliser NumPy et les autres bibliothèques sans les réécrire.
            </p>
          </div>
          <Architecture />
        </div>
      </section>

      <section className="section voile">
        <div className="cadre">
          <div className="intro">
            <h2>Par où commencer ?</h2>
          </div>
          <div className="departs">
            <div>
              <h3>Vous débutez</h3>
              <p>
                Seize leçons courtes, chacune avec un programme à modifier. Aucune installation, aucun compte.
              </p>
              <Link href="/visite">Commencer la visite guidée</Link>
            </div>
            <div>
              <h3>Vous programmez déjà</h3>
              <p>Ce qui reste pareil, ce qui change et les réflexes à perdre en arrivant de Python.</p>
              <Link href="/docs/depuis-python">Comparer avec Python</Link>
            </div>
            <div>
              <h3>Vous êtes curieux</h3>
              <p>Nombres premiers, caisse de magasin ou sapin en étoiles : des programmes à exécuter et à détourner.</p>
              <Link href="/exemples">Parcourir les exemples</Link>
            </div>
          </div>
        </div>
      </section>

      <section className="section marine">
        <div className="cadre">
          <div className="intro">
            <h2>Quatre phases, une porte à franchir après chacune.</h2>
            <p>On ne passe à la phase suivante que lorsque le critère de la porte est rempli.</p>
          </div>
          <ol className="phases">
            {PHASES.map((p) => (
              <li key={p.nom} className={p.faite ? "faite" : undefined}>
                <h3>{p.nom}</h3>
                <p>{p.contenu}</p>
                <p className="porte">
                  <strong>{p.faite ? "Porte atteinte" : "Porte à franchir"}</strong>
                  {p.porte}
                </p>
              </li>
            ))}
          </ol>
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
              sizes="(max-width: 800px) 90vw, 400px"
            />
          </div>
          <div>
            <h2>Winamou Florent</h2>
            <p className="titre">Ingénieur en génie logiciel, NEXUS TECHNOLOGIES</p>
            <p>
              Créateur de Feron. L'idée tient dans le nom : « ferō » veut dire porter en latin. Un même langage
              porte la sûreté de Rust et l'écosystème de Python, avec des mots que l'on comprend dès la première
              lecture.
            </p>
            <p>Le projet avance par petites versions utilisables, chacune testée avant la suivante.</p>
            <Link className="bouton" href="/docs/feuille-de-route">
              Suivre l'avancement
            </Link>
          </div>
        </div>
      </section>
    </>
  );
}
