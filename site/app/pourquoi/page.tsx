import type { Metadata } from "next";
import Link from "next/link";
import { Bibliotheques } from "@/components/Bibliotheques";
import { Code, colorer } from "@/components/Code";
import { QUESTIONS } from "@/components/Questions";

import { EXEMPLES, PUBLICS } from "@/lib/exemples";
import { executerIci } from "@/lib/feron-construction";


export const metadata: Metadata = {
  title: "Pourquoi Feron",
  description:
    "Pourquoi un langage en français qui justifie ses résultats, pour qui, et ce que Rust apporte.",
};

const PAIE = `brut = exact("2400.00")
retenues = exact("0.00")
pour taux dans [exact("0.0050"), exact("0.0690")]:
    retenues += arrondir(brut * taux, 2)

toujours net = brut - retenues
pourquoi net`;

const REGLE = `fonction remise(client, montant):
    si client == "école" et montant >= 200:
        retourner montant * 15 // 100
    sinon si montant >= 500:
        retourner montant * 10 // 100
    sinon:
        retourner 0

afficher("Remise :", remise("école", 240))`;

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
  return erreur.rendu.replace("essai.fe, ", "");
}

export default async function Pourquoi() {
  const publics = await Promise.all(
    PUBLICS.map(async (v) => {
      const code = PROGRAMME.get(v.exemple)!;
      return { ...v, code, sortie: await resultat(code) };
    }),
  );
  const preuves = await Promise.all(PREUVES.map(async (p) => ({ ...p, message: await refus(p.code) })));
  const paie = await resultat(PAIE);
  await resultat(REGLE);
  return (
    <div className="page">
      <div className="cadre pourquoi">
        <h1>Pourquoi Feron</h1>
        <p className="chapeau">
          Parce qu'un programme qui calcule une paie, une facture ou un stock doit pouvoir s'expliquer. Voici nos raisons, avec
          des programmes à l'appui.
        </p>

        <section>
          <h2>Un résultat doit pouvoir se justifier.</h2>
          <p>
            Un salarié demande pourquoi son net a changé. Un client conteste une facture. Dans Feron, la réponse est dans le
            programme : <code>pourquoi</code> remonte les calculs qui ont vraiment eu lieu, avec leurs lignes.
          </p>
          <div className="pourquoi-calcul">
            <Code titre="paie.fe">{PAIE}</Code>
            <Code langue="texte" titre="Feron répond">
              {paie ?? ""}
            </Code>
          </div>
          <p>
            Deux autres instructions vont avec. <code>toujours</code> tient une formule à jour, <code>tout ou rien</code>{" "}
            annule une opération qui échoue en route. Feron les réunit dans le langage même, avec des mots
            français. <Link href="/docs/pourquoi">Voir leurs règles et leurs limites</Link>
          </p>
        </section>

        <section>
          <h2>Une règle que tout le service peut relire.</h2>
          <div className="duo pourquoi-duo">
            <Code titre="remise.fe">{REGLE}</Code>
            <div>
              <p>
                La personne qui connaît la règle n'est pas toujours celle qui programme. Ici, elle peut comparer le programme
                à son document, phrase par phrase.
              </p>
              <p>
                Les messages d'erreur et la documentation parlent la même langue. Pour qui débute, il reste la logique à
                apprendre, pas l'anglais en plus.
              </p>
            </div>
          </div>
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
          <h2>Un langage qui tient debout seul.</h2>
          <p>
            Le moteur est écrit en Rust. Le vérificateur, le débogueur, le formateur, les modules fournis, Feron UI et les
            paquets en font partie : tout cela marche sans Python.
          </p>
          <p>
            Pour l'intelligence artificielle, les données ou les graphiques, un programme peut importer une bibliothèque
            externe. Elle appartient à ses auteurs et demande Python, compris dans les fichiers à télécharger. Les dates, les
            fichiers et les calculs d'argent n'en ont pas besoin.
          </p>
          <p>
            <Link href="/docs/comparaison">Comparer Feron avec d'autres langages</Link>
          </p>
        </section>
      </div>

      <section className="section marine domaines-section">
        <div className="cadre">
          <div className="intro">
            <h2>Un graphique, une IA, un site web.</h2>
            <p>
              Les grandes bibliothèques de Python s'emploient depuis Feron. Voici chaque programme, et ce qu'il a produit sur
              notre machine d'essai.
            </p>
          </div>
          <Bibliotheques />
        </div>
      </section>

      <div className="cadre pourquoi">
        <section>
          <h2>Ce que Rust apporte.</h2>
          <p>
            Le même moteur, compilé en WebAssembly, s'exécute dans cette page. Il surveille aussi ses propres limites : voici ce qu'il répond à trois programmes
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
          <h2>Ce que vous y gagnez.</h2>
          <dl className="liste-questions">
            <div>
              <dt>Vous répondez tout de suite</dt>
              <dd>« Pourquoi ce montant ? » La réponse est une instruction du programme, pas une matinée de recherche.</dd>
            </div>
            <div>
              <dt>Vous faites relire la règle à qui la connaît</dt>
              <dd>La comptable, le chef de rayon ou l'enseignante lisent le même texte que vous.</dd>
            </div>
            <div>
              <dt>Vous gardez les bibliothèques de Python</dt>
              <dd>NumPy, pandas et les autres s'importent quand le programme en a besoin.</dd>
            </div>
            <div>
              <dt>Vous êtes libre</dt>
              <dd>
                Feron est gratuit et son code est public. Des mots peuvent encore changer avant la
                version 1, et chaque changement est <Link href="/docs/nouveautes">annoncé</Link>.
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
