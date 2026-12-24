import type { Metadata } from "next";
import Link from "next/link";
import { Bibliotheques } from "@/components/Bibliotheques";
import { Code, colorer } from "@/components/Code";
import { QUESTIONS } from "@/components/Questions";
import { Traduction } from "@/components/Traduction";
import { EXEMPLES, PUBLICS } from "@/lib/exemples";
import { executerIci } from "@/lib/feron-construction";
import { MOTS_CLES } from "@/lib/site";

export const metadata: Metadata = {
  title: "Pourquoi Feron",
  description:
    "Pourquoi un langage en français, pour qui, ce qu'il garde de Python, ce que Rust apporte et quelles sont ses limites.",
};

// Les mots de Python à connaître pour lire chaque programme, puis ceux de Feron.
const PROGRAMMES = [
  {
    langue: "python" as const,
    titre: "Python",
    mots: ["def", "for", "in", "if", "not", "return", "True", "False", "print"],
    code: `def tous_admis(notes):
    for note in notes:
        if not note >= 10:
            return False
    return True

print(tous_admis([12, 15, 9]))`,
  },
  {
    langue: "feron" as const,
    titre: "Feron",
    mots: ["fonction", "pour", "dans", "si", "non", "retourner", "vrai", "faux", "afficher"],
    code: `fonction tous_admis(notes):
    pour note dans notes:
        si non note >= 10:
            retourner faux
    retourner vrai

afficher(tous_admis([12, 15, 9]))`,
  },
];

const PREUVES = [
  {
    titre: "Une fonction qui s'appelle sans fin",
    texte: "Feron arrête le programme de lui-même et nomme la fonction en cause.",
    code: `fonction compter(n):
    retourner compter(n + 1)

compter(0)`,
  },
  {
    titre: "Un texte démesuré",
    texte: "La taille est vérifiée avant de créer le texte, pas après.",
    code: '"a" * 10 ** 9',
  },
  {
    titre: "Un oubli dans une liste",
    texte: "Le message rappelle les rangs qui existent.",
    code: `notes = [12, 15]
notes[5]`,
  },
];

const PROGRAMME = new Map(EXEMPLES.flatMap((g) => g.exemples).map((e) => [e.id, e.code]));

async function resultat(code: string) {
  const { sortie, valeur, erreur } = await executerIci(code);
  if (erreur) throw new Error(erreur.rendu);
  return sortie.trimEnd() || valeur;
}

async function refus(code: string) {
  const { erreur } = await executerIci(code);
  if (!erreur) throw new Error(`« ${code} » devrait donner une erreur`);
  return erreur.rendu.replace("essai.feron, ", "");
}

export default async function Pourquoi() {
  const publics = await Promise.all(
    PUBLICS.map(async (v) => {
      const code = PROGRAMME.get(v.exemple)!;
      return { ...v, code, sortie: await resultat(code) };
    }),
  );
  const preuves = await Promise.all(PREUVES.map(async (p) => ({ ...p, message: await refus(p.code) })));
  await resultat(PROGRAMMES[1].code);
  return (
    <div className="page">
      <div className="cadre pourquoi">
        <h1>Pourquoi Feron</h1>
        <p className="chapeau">
          Un langage de plus demande de bonnes raisons. Voici les nôtres, avec des programmes à l'appui, puis les cas où
          Feron n'est pas le bon choix.
        </p>

        <section>
          <h2>Apprendre une difficulté à la fois.</h2>
          <p>
            Voici le même programme deux fois. Pour lire le premier, il faut connaître {PROGRAMMES[0].mots.length} mots
            anglais avant même de comprendre ce qu'il fait. Dans le second, ils sont remplacés par des mots français.
          </p>
          <div className="duo pourquoi-duo">
            {PROGRAMMES.map((p) => (
              <div key={p.titre}>
                <Code langue={p.langue} titre={p.titre}>
                  {p.code}
                </Code>
                <ul className="mots-anglais" aria-label={`Mots à connaître en ${p.titre}`}>
                  {p.mots.map((m) => (
                    <li key={m}>{m}</li>
                  ))}
                </ul>
              </div>
            ))}
          </div>
          <p>
            Les messages d'erreur suivent la même règle. Quand un programme ne marche pas, l'explication arrive dans la
            langue où l'on réfléchit au problème.
          </p>
        </section>

        <section>
          <h2>Pour qui, et pour quoi faire.</h2>
          <p>Chaque résultat ci-dessous a été calculé par Feron. Ouvrez un programme dans la console pour le modifier.</p>
          {publics.map((v) => (
            <article className="public" id={v.id} key={v.id}>
              <div>
                <strong>{v.qui}</strong>
                <h3>{v.cas}</h3>
                <p>{v.texte}</p>
                <p>
                  <Link href={`/console#code=${encodeURIComponent(v.code)}`}>Modifier dans la console</Link>
                </p>
              </div>
              <div className="code">
                <pre tabIndex={0}>
                  <code>{colorer(v.code, "feron")}</code>
                </pre>
                <pre className="sortie">{v.sortie}</pre>
              </div>
            </article>
          ))}
        </section>

        <section>
          <h2>Ce que vous gardez de Python.</h2>
          <div className="partage">
            <div>
              <p>
                La structure des programmes : l'indentation, les priorités des opérateurs, les listes, les
                dictionnaires, les classes, les décorateurs, les compréhensions.
              </p>
              <p>
                Les bibliothèques aussi : une bibliothèque installée pour Python s'importe dans Feron. Vous n'attendez
                pas que quelqu'un la réécrive.
              </p>
              <p>
                <Link href="/docs/depuis-python">Lire les différences avec Python</Link>
              </p>
            </div>
            <Traduction />
          </div>
        </section>
      </div>

      <section className="section marine domaines-section">
        <div className="cadre">
          <div className="intro">
            <h2>Ce que l'on peut construire.</h2>
            <p>
              Un extrait par domaine. Ces programmes demandent Feron et Python sur votre ordinateur : le site montre le
              code, sans résultat.
            </p>
          </div>
          <Bibliotheques />
        </div>
      </section>

      <div className="cadre pourquoi">
        <section>
          <h2>Ce que Rust apporte.</h2>
          <p>
            L'interpréteur est écrit en Rust. Il fonctionne sans Python, et le même code, compilé en WebAssembly,
            s'exécute dans cette page. Il surveille aussi ses propres limites : voici ce qu'il répond à trois programmes
            fautifs.
          </p>
          <div className="preuves">
            {preuves.map((p) => (
              <div key={p.titre}>
                <div>
                  <h3>{p.titre}</h3>
                  <p>{p.texte}</p>
                </div>
                <div className="code">
                  <pre tabIndex={0}>
                    <code>{colorer(p.code, "feron")}</code>
                  </pre>
                  <pre className="sortie erreur-reelle" tabIndex={0}>
                    {p.message}
                  </pre>
                </div>
              </div>
            ))}
          </div>
        </section>

        <section>
          <h2>Passer de Feron à Python.</h2>
          <p>
            Le jour où vous en avez besoin, voici la correspondance. Les fonctions de base changent aussi de nom :
            afficher devient print, longueur devient len.
          </p>
          <div className="tableau mots">
            <table>
              <thead>
                <tr>
                  <th>Feron</th>
                  <th>Python</th>
                  <th>À quoi ça sert</th>
                </tr>
              </thead>
              <tbody>
                {MOTS_CLES.map(([feron, python, role]) => (
                  <tr key={`${feron}|${python}`}>
                    <td>
                      <code>{feron}</code>
                    </td>
                    <td>
                      {python ? <code>{python}</code> : "Aucun"}
                    </td>
                    <td>{role}</td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        </section>

        <section>
          <h2>Quand choisir autre chose.</h2>
          <dl className="liste-questions">
            <div>
              <dt>Votre équipe travaille en anglais</dt>
              <dd>Un code que tous lisent vaut mieux qu'un code que vous seul préférez. Prenez Python.</dd>
            </div>
            <div>
              <dt>Vous avez besoin d'une syntaxe figée</dt>
              <dd>Feron n'a pas atteint sa version 1. D'ici là, un programme peut demander des retouches.</dd>
            </div>
            <div>
              <dt>Votre programme repose sur des générateurs</dt>
              <dd>Feron n'a pas d'équivalent de yield. Une liste ou une compréhension convient souvent, pas toujours.</dd>
            </div>
            <div>
              <dt>Vous cherchez avant tout la vitesse</dt>
              <dd>
                Feron démarre vite, mais ses appels de fonction restent plus lents que ceux de Python. Nos{" "}
                <Link href="/docs/mesures">mesures</Link> montrent les deux.
              </dd>
            </div>
          </dl>
        </section>

        <section id="questions">
          <h2>Questions fréquentes.</h2>
          <dl className="liste-questions">
            {QUESTIONS.map((q) => (
              <div key={q.question}>
                <dt>{q.question}</dt>
                <dd>{q.reponse}</dd>
              </div>
            ))}
          </dl>
          <div className="actions">
            <Link className="bouton" href="/visite">
              Commencer la visite
            </Link>
            <Link className="bouton contour sur-blanc" href="/telecharger">
              Installer Feron
            </Link>
          </div>
        </section>
      </div>
    </div>
  );
}
