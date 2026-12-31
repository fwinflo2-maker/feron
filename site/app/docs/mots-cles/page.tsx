import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Essai } from "@/components/Console";
import { MOTS_CLES } from "@/lib/site";
import { Fautes } from "../_fautes";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Mots-clés",
  description: "Tous les mots-clés de Feron et leur rôle.",
};

export default function MotsCles() {
  return (
    <>
      <h1>Mots-clés</h1>
      <p className="chapo">Les mots qui structurent un programme, et ce qu'ils font.</p>
      <Tableau
        titres={["Mot", "Rôle"]}
        lignes={MOTS_CLES.map(([feron, , role]) => ["`" + feron + "`", role])}
      />
      <p>
        <code>sinon si</code> et <code>tant que</code> s'écrivent en deux mots mais forment un seul mot-clé. Tous
        s'écrivent en minuscules, avec leurs accents.
      </p>

      <p className="note">
        Depuis la 0.5, plusieurs de ces mots ont une forme plus française, comme <code>renvoyer</code> ou{" "}
        <code>rattraper</code>. Elle est dans <Link href="/docs/version-0-5">la version 0.5 en détail</Link>. Les deux marchent.
      </p>

      <p className="note">
        Depuis la 0.14, à titre expérimental : <code>énumération</code>, <code>selon</code>, <code>cas</code> et <code>à défaut</code>.
        Ils sont expliqués dans <Link href="/docs/version-0-14">la version 0.14 en détail</Link>. Depuis la 0.15 :{" "}
        <code>parce que</code>, et <code>en clair</code> ou <code>en données</code> après <code>pourquoi</code>, expliqués dans{" "}
        <Link href="/docs/pourquoi">Expliquer, suivre, annuler</Link>.
      </p>

      <h2>Les mots réservés</h2>
      <p>Ils ne peuvent pas servir de nom à une variable ou à une fonction :</p>
      <Code langue="texte">{`si        sinon      sinon si   pour       dans       tant que   arrêter
continuer fonction   retourner  importer   depuis     comme      essayer
sauf      vrai       faux       rien       et         ou         non`}</Code>
      <h3>Les mots réservés à leur place seulement</h3>
      <p>
        <code>classe</code>, <code>avec</code>, <code>supprimer</code>, <code>finalement</code>, <code>asynchrone</code>,{" "}
        <code>attendre</code>, <code>toujours</code>, <code>pourquoi</code> et <code>tout ou rien</code> ne sont des mots du langage qu'au début de leur construction. Ailleurs, ce sont des noms
        ordinaires : une école peut avoir une variable <code>classe</code>.
      </p>
      <Essai>{'classe = "sixième"\nafficher("Élèves de", classe)\n\nclasse École:\n    niveau = classe\n\nÉcole.niveau'}</Essai>

      <h2>Ce qui n'est pas un mot-clé</h2>
      <ul>
        <li>
          <code>afficher</code>, <code>longueur</code> ou <code>échouer</code> sont des{" "}
          <Link href="/docs/fonctions-fournies">fonctions fournies</Link> : elles s'appellent avec des parenthèses.
        </li>
        <li>
          <code>soi</code> est le nom que l'on donne par habitude au premier paramètre d'une{" "}
          <Link href="/docs/classes">méthode</Link>.
        </li>
        <li>
          Il n'y a pas de mot pour lever une erreur : on appelle <code>échouer(...)</code>.
        </li>
      </ul>

      <Fautes
        liste={[
          {
            titre: "Écrire un mot d'un autre langage",
            code: `while vrai:
    afficher(1)`,
            message: `Erreur de syntaxe : « while » n'existe pas en Feron
  --> programme.fe, ligne 1, colonne 1
  |
1 | while vrai:
  | ^^^^^
  = aide : écrivez tant que condition:`,
            texte: "Feron reconnaît plusieurs mots anglais et donne leur équivalent.",
          },
          {
            titre: "Prendre un mot réservé comme nom",
            code: `pour = 3`,
            message: `Erreur de syntaxe : valeur attendue, « = » trouvé
  --> programme.fe, ligne 1, colonne 6
  |
1 | pour = 3
  |      ^`,
            texte: "Choisissez un autre nom, ou précisez-le : `pour_cent`.",
          },
        ]}
      />
    </>
  );
}
