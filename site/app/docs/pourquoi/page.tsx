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
        Trois instructions au cœur de Feron : <code>pourquoi</code> justifie un résultat, <code>toujours</code> tient une
        formule à jour, <code>tout ou rien</code> annule ce qui échoue.
      </p>

      <h2>À quoi ça sert</h2>
      <p>
        Un programme de gestion est souvent interrogé : pourquoi ce montant, pourquoi ce stock ? Il doit aussi rester juste
        quand une donnée change, et ne pas s'arrêter au milieu d'une opération. Ces trois besoins sont courants. Les traiter
        à la main demande du code, que l'on oublie de mettre à jour.
      </p>

      <h2>pourquoi : d'où vient cette valeur</h2>
      <Essai>{apercu.pourquoi.code}</Essai>
      <p>
        L'explication vient de ce qui s'est vraiment passé : chaque affectation, chaque condition, avec sa ligne. Elle
        s'arrête à 6 niveaux et 40 lignes (25 jusqu'à la 0.6.0).
      </p>
      <p className="note">
        Ces trois instructions sont renforcées depuis la <Link href="/docs/version-0-7">0.7.0</Link>.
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

      <h3>Garder l'explication</h3>
      <p>
        L'explication est un texte. Joignez-la à un bulletin, ou rangez-la dans un journal.
      </p>
      <Essai>{`retenues = {"santé": exact("12.00"), "retraite": exact("165.60")}
brut = exact("2400.00")
toujours net = brut - somme(retenues.valeurs())

pourquoi net comme raison
afficher("Net à payer :", net)
afficher("Détail pour le salarié")
afficher(raison)`}</Essai>

      <h2>toujours : une formule à jour</h2>
      <Essai>{apercu.toujours.code}</Essai>
      <p>
        La formule est recalculée à chaque lecture, comme dans un tableur. Le nom ne peut pas recevoir une autre valeur :{" "}
        <code>total = 3</code> est une erreur. Dans une classe, elle vaut pour chaque objet :
      </p>
      <Essai>{`classe Facture:
    fonction __créer__(soi):
        soi.lignes = []

    toujours total = somme([q * prix pour q, prix dans soi.lignes])

f = Facture()
f.lignes.ajouter((3, exact("2.50")))
afficher(f.total)
f.lignes.ajouter((1, exact("10.00")))
afficher(f.total)`}</Essai>

      <p>
        Lire souvent une formule longue à calculer coûte du temps, puisqu'elle est refaite à chaque fois. Dans une boucle,
        rangez d'abord sa valeur dans une variable.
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
      <h3>Un virement entre deux comptes</h3>
      <p>
        <code>exige</code> donne la règle à respecter. Placée à la fin du bloc, elle juge le résultat : si elle n'est pas
        tenue, les deux comptes redeviennent ce qu'ils étaient.
      </p>
      <Essai>{`comptes = {"caisse": exact("100.00"), "banque": exact("50.00")}

fonction virer(source, cible, montant):
    tout ou rien:
        comptes[source] -= montant
        comptes[cible] += montant
        exige comptes[source] >= 0, f"solde insuffisant : {source}"

pour montant dans [exact("30.00"), exact("500.00")]:
    essayer:
        virer("caisse", "banque", montant)
        afficher("Viré :", montant)
    sauf comme erreur:
        afficher("Refusé :", erreur)

afficher(comptes)`}</Essai>

      <h2>Les erreurs fréquentes</h2>
      <h3>Rattraper l'erreur à l'intérieur du bloc</h3>
      <p>
        <code>tout ou rien</code> annule quand une erreur <em>sort</em> du bloc. Ici, elle est rattrapée avant : le stock
        reste négatif. Placez <code>essayer</code> autour du bloc, pas dedans.
      </p>
      <Essai>{`stock = {"riz": 5}

tout ou rien:
    essayer:
        stock["riz"] -= 8
        exige stock["riz"] >= 0, "stock insuffisant"
    sauf comme erreur:
        afficher("Erreur :", erreur)

afficher(stock)`}</Essai>
      <h3>Donner une valeur à une formule</h3>
      <Essai>{`toujours total = 2 + 3
total = 10`}</Essai>
      <h3>Mettre du hasard ou une action dans une formule</h3>
      <p>
        Elle s'exécute à chaque lecture : deux lectures peuvent donner deux valeurs. Gardez <code>toujours</code> pour un
        calcul, et rien d'autre.
      </p>

      <h2>Pour aller plus loin</h2>
      <ul>
        <li>
          <Link href="/docs/metier">Feron Métier</Link> : nombres exacts, arrondis et répartitions.
        </li>
        <li>
          <Link href="/docs/exceptions">Gérer les erreurs</Link> : rattraper, puis signaler.
        </li>
        <li>
          <Link href="/docs/comparaison">Feron et les autres langages</Link> : comment d'autres traitent ces besoins.
        </li>
      </ul>
    </>
  );
}
