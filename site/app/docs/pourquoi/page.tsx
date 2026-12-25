import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";
import apercu from "@/contenu/apercu.json";

export const metadata: Metadata = {
  title: "Expliquer, suivre, annuler",
  description: "pourquoi explique une valeur, toujours garde une formule à jour, tout ou rien annule une opération ratée.",
};

export default function Pourquoi() {
  return (
    <>
      <h1>Expliquer, suivre, annuler</h1>
      <p className="chapo">
        Trois instructions de Feron : <code>pourquoi</code>, <code>toujours</code> et <code>tout ou rien</code>.
      </p>

      <h2>pourquoi : d'où vient cette valeur</h2>
      <Essai>{apercu.pourquoi.code}</Essai>
      <p>
        L'explication vient de ce qui s'est vraiment passé : chaque affectation, chaque condition, avec sa ligne. Elle
        s'arrête à 6 niveaux et 40 lignes (25 jusqu'à la 0.6.0).
      </p>
      <p className="note">
        Ces trois instructions sont renforcées dans la <Link href="/docs/version-0-7">0.7.0, en préparation</Link>. Les programmes
        de cette page s'exécutent déjà avec elle.
      </p>
      <ul>
        <li>
          On peut interroger une variable, un attribut ou un élément : <code>pourquoi compte.solde</code>,{" "}
          <code>pourquoi stock["cahier"]</code>.
        </li>
        <li>
          Le programme entier est suivi, ce qui ralentit beaucoup une longue boucle. Retirez l'instruction une fois la
          réponse trouvée.
        </li>
        <li>Ce qui se passe dans une bibliothèque Python n'est pas suivi.</li>
        <li>
          À partir de la 0.7.0, une somme montre ses 10 dernières parts, et <code>pourquoi total comme raison</code> range la
          réponse dans une variable.
        </li>
      </ul>

      <h2>toujours : une formule à jour</h2>
      <Essai>{apercu.toujours.code}</Essai>
      <p>
        La formule est recalculée à chaque lecture, comme dans un tableur. Le nom ne peut pas recevoir une autre valeur :{" "}
        <code>total = 3</code> est une erreur. Dans une classe, <code>toujours aire = soi.l * soi.h</code> vaut pour
        chaque objet.
      </p>

      <h2>tout ou rien : annuler ce qui a échoué</h2>
      <Essai>{apercu.toutOuRien.code}</Essai>
      <p>
        Si une erreur sort du bloc, les variables, les listes, les dictionnaires et les objets redeviennent ce qu'ils
        étaient. Sans <code>sauf</code>, l'erreur continue ensuite son chemin.
      </p>
      <p>
        À partir de la 0.7.0, ce qu'une fonction Python a changé dans une valeur de Feron est remis aussi. Un objet propre à
        Python ne l'est pas.
      </p>
      <p>
        Ce qui a quitté la mémoire ne revient pas : un texte affiché, un fichier écrit, une requête envoyée. Pour rattraper
        une erreur sans rien annuler, employez <Link href="/docs/exceptions">essayer</Link>.
      </p>
    </>
  );
}
