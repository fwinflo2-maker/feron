import type { Metadata } from "next";
import Link from "next/link";
import { ChercherBibliotheque } from "@/components/ChercherBibliotheque";
import { Code } from "@/components/Code";
import { Commande } from "@/components/Commande";
import { ancres, enMots } from "@/lib/ancres";
import { DOMAINES, ESSAI_TERMINE, NOMBRE_APPROUVEES, NOMBRE_BIBLIOTHEQUES, type Bibliotheque } from "@/lib/bibliotheques";
import { cellule, Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Bibliothèques pour Feron",
  description: `${NOMBRE_BIBLIOTHEQUES} bibliothèques à employer en français, l'intelligence artificielle d'abord, avec la commande et un exemple pour chacune.`,
};

const PLACES = ancres(DOMAINES.map((d) => d.domaine));

function Fiche({ b, domaine }: { b: Bibliotheque; domaine: string }) {
  return (
    <details className="biblio" data-cherche={enMots(`${b.nom} ${b.module} ${b.role} ${domaine}`)}>
      <summary>
        <strong>{b.nom}</strong> <span>{cellule(b.role)}</span>
      </summary>
      <div>
        <Commande>{`feron installer ${[b.nom, b.avec].filter(Boolean).join(" ")}`}</Commande>
        <p>
          Dans le programme : <code>importer {b.module}</code>.{b.avec && ` L'exemple emploie aussi ${b.avec}.`}
        </p>
        <Code>{b.code}</Code>
        <Code langue="texte" titre={ESSAI_TERMINE ? "Résultat" : "Résultat attendu"}>
          {b.sortie}
        </Code>
        {b.exception && (
          <p>
            <strong>Pas encore approuvée.</strong> {cellule(b.exception)}
          </p>
        )}
        {b.remarque && <p>{cellule(b.remarque)}</p>}
        {b.relier && <p>Elle se relie à un service ou à un appareil. L'exemple et notre essai ne s'y connectent pas.</p>}
        {b.licence && (
          <p>
            <strong>{b.licence}</strong> Elle pose des conditions à qui distribue un programme : lisez-la avant de donner ou de
            vendre le vôtre.
          </p>
        )}
      </div>
    </details>
  );
}

export default function Bibliotheques() {
  return (
    <>
      <h1>Bibliothèques pour Feron</h1>
      <p className="chapo">
        Apprendre à partir de données, analyser un texte, parler à un modèle, mais aussi créer un site ou un document : installez
        une bibliothèque, puis écrivez votre programme en français.
      </p>
      <Commande>feron installer scikit-learn</Commande>
      <Code titre="notes.fe">{`depuis sklearn.linear_model importer LinearRegression

heures = [[1], [2]]
notes = [2, 4]
modèle = LinearRegression().fit(heures, notes)

prévision = modèle.predict([[3]])[0]
afficher("Pour 3 heures :", arrondir(décimal(prévision), 6))`}</Code>
      <p>
        Le modèle apprend le lien entre deux séries de nombres, puis prévoit la valeur suivante. La commande se lance dans le
        dossier du projet. Elle est la même pour toutes, et demande une connexion à internet.
      </p>

      <p>
        <Link href="/docs/bibliotheques-pas-a-pas">Une bibliothèque, pas à pas</Link> suit ce petit projet du début à la fin, erreurs comprises.
      </p>

      <h2>Ce que veut dire « approuvée »</h2>
      {ESSAI_TERMINE ? (
        <p>
          Une bibliothèque approuvée a été installée et employée avec succès par notre essai automatique, sous Windows, Linux et
          macOS. C'est le cas de {NOMBRE_APPROUVEES} des {NOMBRE_BIBLIOTHEQUES} bibliothèques de cette page. La fiche des autres dit
          ce qui manque. L'essai exécute le petit programme montré pour chacune, pas toute la bibliothèque.
        </p>
      ) : (
        <p>
          Une bibliothèque est approuvée quand notre essai automatique l'a installée et employée avec succès sous Windows, Linux et
          macOS, avec le petit programme montré pour elle. <strong>Cet essai est en cours</strong> : les{" "}
          {NOMBRE_BIBLIOTHEQUES} bibliothèques de cette page sont candidates, et certaines peuvent encore être retirées.
        </p>
      )}
      <p>
        Certaines se relient à un service ou à un appareil : une base de données, un automate, un paiement, une messagerie. Pour
        elles, l'essai vérifie qu'elles s'installent et répondent, sans se connecter.
      </p>
      <p className="note">
        Ce n'est pas une garantie de sécurité : nous n'avons pas relu leur code. Ces bibliothèques viennent de l'écosystème
        Python et appartiennent à leurs auteurs. Chacune a sa licence.
      </p>
      <p>
        Les exemples s'exécutent sur votre ordinateur, pas dans la console de ce site. Les noms propres à une bibliothèque restent
        ceux de sa documentation, le plus souvent en anglais.
      </p>

      <h2>Quelle version de Python</h2>
      <p>
        Feron est essayé avec Python 3.9 à 3.15, sous Windows, Linux et macOS. L'installateur Windows contient la 3.13, celle
        qu'emploie l'essai des bibliothèques sur les trois systèmes. Pour voir celui de votre projet, tapez{" "}
        <code>feron python</code>.
      </p>
      <p>
        Une bibliothèque, elle, peut manquer pour un Python récent, tant que ses auteurs ne l'ont pas préparée pour lui. Elle peut
        aussi ne plus accepter un Python ancien. Sous Linux, nous avons essayé la même liste avec deux autres versions : tous les
        programmes réussissent avec la 3.12, et tous sauf celui de Gensim avec la 3.14.
      </p>

      <h2>La liste, par domaine</h2>
      <nav aria-label="Domaines">
        <ul className="biblio-domaines">
          {DOMAINES.map((d, i) => (
            <li key={d.domaine}>
              <a href={`#${PLACES[i]}`}>{d.domaine}</a> <small>{d.liste.length}</small>
            </li>
          ))}
        </ul>
      </nav>
      <ChercherBibliotheque nombre={NOMBRE_BIBLIOTHEQUES}>
        {DOMAINES.map((d, i) => (
          <section key={d.domaine} data-domaine>
            <h3 id={PLACES[i]}>{d.domaine}</h3>
            {d.liste.some((b) => b.nom === "anthropic" || b.nom === "openai") && (
              <p className="note">
                Anthropic, OpenAI et les autres fournisseurs en ligne demandent un compte et une clé, à créer chez eux, et l'emploi
                peut être facturé. N'écrivez jamais une vraie clé dans le programme : rangez-la dans une variable d'environnement,
                comme <code>ANTHROPIC_API_KEY</code> ou <code>OPENAI_API_KEY</code>, que la bibliothèque lit elle-même. Dans les
                exemples, la clé est fausse et rien n'est envoyé.
              </p>
            )}
            {d.liste.map((b) => (
              <Fiche key={b.nom} b={b} domaine={d.domaine} />
            ))}
          </section>
        ))}
      </ChercherBibliotheque>

      <h2>Une bibliothèque qui n'est pas dans la liste</h2>
      <p>
        Elle s'installe aussi par son nom, avec la même commande. Nous ne l'avons pas essayée : elle peut marcher, ou non. Avant de
        l'installer :
      </p>
      <ul>
        <li>vérifiez l'orthographe du nom, lettre par lettre : des noms se ressemblent ;</li>
        <li>vérifiez son auteur, sur la page de la bibliothèque : une bibliothèque a les mêmes droits que votre programme.</li>
      </ul>
      <p>
        <Link href="/docs/bibliotheques-fonctionnement">Comment ça marche</Link> explique où trouver cette page et ce nom.
      </p>

      <h2>Gérer celles d'un projet</h2>
      <Tableau
        titres={["Commande", "Effet"]}
        lignes={[
          ["`feron installer flask requests`", "En installe plusieurs"],
          ["`feron installer \"flask==3.0\"`", "Choisit une version"],
          ["`feron installer`", "Installe tout ce que le projet énumère, sur un autre ordinateur par exemple"],
          ["`feron lister`", "Montre celles du projet et leur version (0.7.0)"],
          ["`feron actualiser flask`", "Prend la dernière version ; sans nom, de toutes (0.7.0)"],
          ["`feron désinstaller flask`", "La retire du projet (0.7.0)"],
        ]}
      />
      <p>
        Les commandes marquées 0.7.0 sont nouvelles dans <Link href="/docs/version-0-7">cette version</Link>. Les autres existaient
        déjà.
      </p>
      <p>
        Si une installation échoue, voyez{" "}
        <Link href="/docs/bibliotheques-fonctionnement">les causes les plus courantes</Link>. Feron a aussi ses{" "}
        <Link href="/docs/bibliotheque">propres modules</Link>, sans rien à installer, et ses{" "}
        <Link href="/docs/paquets">paquets écrits en Feron</Link>.
      </p>
    </>
  );
}
