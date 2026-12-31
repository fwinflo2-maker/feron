import type { Metadata } from "next";
import Link from "next/link";
import { COMPATIBILITE, AVANCEES, EXIGENCES, GENERATIONS, PASSAGES, STATUTS, VERSIONS, type Generation, type Statut } from "@/lib/generations";
import { DEPOT, PHASES, VERSION } from "@/lib/site";
import { cellule, Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Feuille de route",
  description: "Les cinq générations de Feron : ce qui sert déjà, ce qui s'écrit, ce qui viendra, et les critères pour le vérifier.",
};

const CRITERES = GENERATIONS.flatMap((g) => g.criteres);
const REMPLIS = CRITERES.filter((c) => c.etat === "rempli").length;

const Marque = ({ de }: { de: Statut }) => (
  <span className="statut" data-statut={de}>
    {STATUTS[de].nom}
  </span>
);

function Points({ titre, points }: { titre: string; points: Generation["disponible"] }) {
  if (!points.length) return null;
  return (
    <>
      <h3>{titre}</h3>
      <ul>
        {points.map((p) => (
          <li key={p.texte}>
            {p.lien ? <Link href={p.lien}>{cellule(p.texte)}</Link> : cellule(p.texte)}
            {p.version && <span className="version"> (depuis la {p.version})</span>}
          </li>
        ))}
      </ul>
    </>
  );
}

export default function FeuilleDeRoute() {
  return (
    <>
      <h1>Feuille de route</h1>
      <p className="chapo">
        Cinq générations, du langage stable à la comparaison avec les langages établis. Elles avancent ensemble, chacune avec
        des critères écrits d'avance. Aucune date n'est promise.
      </p>

      <h2>Où en est Feron</h2>
      <ol className="route-tete">
        {GENERATIONS.map((g, i) => (
          <li key={g.id}>
            <div>
              <a href={`#${g.id}`}>
                {i + 1}. {g.nom}
              </a>
              <Marque de={g.statut} />
            </div>
            <p>{cellule(g.raison)}</p>
          </li>
        ))}
      </ol>
      <h3>Ce que veulent dire les états</h3>
      <dl className="route-sens">
        {(Object.keys(STATUTS) as Statut[]).map((s) => (
          <div key={s}>
            <dt>
              <Marque de={s} />
            </dt>
            <dd>{STATUTS[s].sens}</dd>
          </div>
        ))}
      </dl>
      <p>
        « En développement » désigne ci-dessous ce qui est écrit et testé, mais absent de la version {VERSION} que vous
        téléchargez. Ces nouveautés peuvent encore changer ou disparaître.
      </p>

      {GENERATIONS.map((g, i) => (
        <section key={g.id} id={g.id} className="route-generation">
          <h2>
            {i + 1}. {g.nom}
          </h2>
          <Marque de={g.statut} />
          <p className="route-vision">{g.titre}</p>
          <p>{cellule(g.vision)}</p>
          <Points titre="Disponible" points={g.disponible} />
          <Points titre="En développement" points={g.developpement} />
          <Points titre="À venir" points={g.avenir} />
          <h3>Ce qui est difficile</h3>
          <p>{cellule(g.difficultes)}</p>
          <h3>Terminée quand</h3>
          <ul className="route-criteres">
            {g.criteres.map((c) => (
              <li key={c.texte} data-etat={c.etat}>
                <strong>{AVANCEES[c.etat]}</strong>
                <span>
                  {cellule(c.texte)}
                  <small>{cellule(c.constat)}</small>
                </span>
              </li>
            ))}
          </ul>
        </section>
      ))}

      <h2 id="participer">Ceux qui vous attendent</h2>
      <p>
        {REMPLIS} critères sur {CRITERES.length} sont remplis. La plupart des autres demandent un regard que l'auteur de Feron ne peut pas
        donner lui-même : le vôtre.
      </p>
      <ul>
        <li>
          <a href={`${DEPOT}/issues/new?template=mesures.yml`}>Refaites les mesures</a> chez vous : une commande, trois minutes environ,
          et vos chiffres, même s'ils sont moins bons.
        </li>
        <li>
          <a href={`${DEPOT}/issues/new?template=projet.yml`}>Montrez ce que vous construisez</a> avec Feron, une de ses bibliothèques ou
          son extension.
        </li>
      </ul>

      <h2>D'une génération à l'autre</h2>
      <p>
        Le travail peut avancer sur plusieurs générations à la fois. Pour déclarer l'une d'elles terminée, il faut tous ses
        critères, et ce dont elle dépend.
      </p>
      <Tableau titres={["Génération", "Elle dépend de", "Pourquoi"]} lignes={PASSAGES} />

      <h2>Trois exigences, partout</h2>
      <p>Elles ne forment pas une sixième étape : chaque génération doit les respecter.</p>
      <Tableau titres={["Exigence", "Aujourd'hui", "Reste à faire"]} lignes={EXIGENCES} />

      <h2>Ce que chaque version a apporté</h2>
      <ul>
        {VERSIONS.map((v) => (
          <li key={v.version}>
            <strong>{v.version}</strong> ({v.generations}). {cellule(v.apport)}.
            {v.tests && (
              <>
                {" "}
                Tests :{" "}
                {v.tests.map((t, i) => (
                  <span key={t.href}>
                    {i > 0 && ", "}
                    <a href={t.href}>{t.titre}</a>
                  </span>
                ))}
                .
              </>
            )}
          </li>
        ))}
      </ul>
      <p>
        Le détail est dans les <Link href="/docs/nouveautes">notes de version</Link>, et le code dans{" "}
        <a href={DEPOT}>le dépôt</a>.
      </p>

      <h2>Le chemin vers la version 1</h2>
      <ol className="phases">
        {PHASES.map((p) => (
          <li key={p.nom} className={p.faite ? "faite" : undefined}>
            <h3>{p.nom}</h3>
            <p>{p.contenu}</p>
            <p className="porte">
              <strong>{p.faite ? "Critère rempli" : "Critère à remplir"}</strong>
              {p.porte}
            </p>
          </li>
        ))}
      </ol>

      <h3 id="compatibilite">Avant la version 1 : stabiliser, puis geler</h3>
      <ul>
        {COMPATIBILITE.avant.map((t) => (
          <li key={t}>{t}</li>
        ))}
      </ul>
      <h3>Après la version 1 : la promesse</h3>
      <p>
        <strong>{COMPATIBILITE.promesse}</strong>
      </p>
      <ul>
        {COMPATIBILITE.apres.map((t) => (
          <li key={t}>{t}</li>
        ))}
      </ul>
      <p>
        Les fonctions expérimentales ne sont pas couvertes, et sont signalées comme telles. La réparation d'un défaut peut
        changer un résultat faux.
      </p>

      <h3>Hors de la version 1</h3>
      <p>
        La version 1 ne contiendra ni compilation native, ni application mobile. Le calcul sur plusieurs cœurs, Feron UI et
        les autres fonctions expérimentales sont livrés, mais la promesse de compatibilité ne les couvre pas encore. Les
        outils pour éditeurs avancent à part, sans la retenir : leur ordre est dans{" "}
        <Link href="/construire#outils">Construire</Link>.
      </p>
    </>
  );
}
