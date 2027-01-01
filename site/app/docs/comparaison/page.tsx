import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Essai } from "@/components/Console";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Feron et les autres langages",
  description:
    "Feron comparé à Python, JavaScript, Java, C#, Go, Rust, COBOL et Excel : expliquer un résultat, tenir une règle, annuler, calculer juste au centime, en français.",
};

// Chaque affirmation sur un autre langage a été lue dans sa documentation
// officielle, le 25 décembre 2026 ; le lien est à côté.
const source = (titre: string, adresse: string) => <a href={adresse}>{titre}</a>;

const ARGENT = [
  ["Feron", "Un type `exact`. Une division qui ne finit pas est refusée : on écrit `diviser(a, b, 2)`", <Link key="f" href="/docs/metier">Feron Métier</Link>],
  ["Python", "Le module `decimal`, exact, avec 28 chiffres d'office. Un tiers est arrondi, sauf si l'on demande une erreur", source("decimal", "https://docs.python.org/3/library/decimal.html")],
  ["JavaScript", "Des nombres binaires, ou des entiers `BigInt` : on compte en centimes. Un type décimal est à l'étude", <>{source("Number", "https://developer.mozilla.org/fr/docs/Web/JavaScript/Reference/Global_Objects/Number")}, {source("proposition Decimal", "https://github.com/tc39/proposal-decimal")}</>],
  ["Java", "`BigDecimal`, exact. Une division qui ne finit pas est une erreur si aucun arrondi n'est donné", source("BigDecimal", "https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/math/BigDecimal.html")],
  ["C#", "Un type `decimal` dans le langage, de 28 à 29 chiffres. Un tiers est arrondi", source("Types numériques", "https://learn.microsoft.com/fr-fr/dotnet/csharp/language-reference/builtin-types/floating-point-numeric-types")],
  ["Go", "Des fractions exactes avec `big.Rat` ; pas de type décimal dans la bibliothèque standard", source("math/big", "https://pkg.go.dev/math/big")],
  ["Rust", "Des entiers et des nombres binaires ; pas de type décimal dans la bibliothèque standard", source("Bibliothèque standard", "https://doc.rust-lang.org/std/index.html")],
  ["COBOL", "Des décimaux dans le langage. Sans `ROUNDED`, les chiffres en trop sont coupés", source("Enterprise COBOL (PDF)", "https://publibfp.dhe.ibm.com/epubs/pdf/igy6lr40.pdf")],
  ["Excel", "15 chiffres, en binaire. La fonction `ARRONDI` corrige les écarts", source("Calculs dans Excel", "https://learn.microsoft.com/fr-fr/troubleshoot/microsoft-365-apps/excel/floating-point-arithmetic-inaccurate-result")],
];

export default function Comparaison() {
  return (
    <>
      <h1>Feron et les autres langages</h1>
      <p className="chapo">
        Feron est fait pour les programmes qui rendent des comptes : une paie, une facture, un stock. Voici le même
        programme en trois langages, puis ce que Feron vous évite d'écrire.
      </p>

      <h2>Le même programme, trois fois</h2>
      <p>
        Une vente sort des articles du stock. Si un article manque, toute la vente est refusée. Le total est exact, au centime.
      </p>
      <h3>En Feron</h3>
      <Essai>{`stock = {"cahier": 40, "règle": 3}
prix = {"cahier": exact("1.99"), "règle": exact("0.85")}
lignes = []
toujours total = somme([q * prix[a] pour a, q dans lignes])

fonction vendre(commande):
    tout ou rien:
        pour article, quantité dans commande.éléments():
            lignes.ajouter((article, quantité))
            stock[article] -= quantité
            exige stock[article] >= 0, f"stock insuffisant : {article}"

vendre({"cahier": 10})
essayer:
    vendre({"cahier": 5, "règle": 4})
sauf comme erreur:
    afficher("Refusé :", erreur)

afficher(stock, total)
pourquoi total`}</Essai>
      <p>
        Le contrôle est à sa place naturelle, au moment de sortir l'article. S'il échoue, <code>tout ou rien</code> remet le
        stock et les lignes. La dernière instruction justifie le total.
      </p>
      <h3>En Python</h3>
      <Code langue="python" titre="vente.py">{`from decimal import Decimal

stock = {"cahier": 40, "règle": 3}
prix = {"cahier": Decimal("1.99"), "règle": Decimal("0.85")}
lignes = []

def total():
    return sum((q * prix[a] for a, q in lignes), Decimal("0.00"))

def vendre(commande):
    # Tout vérifier d'abord, tout modifier ensuite.
    for article, quantite in commande.items():
        if stock[article] < quantite:
            raise ValueError(f"stock insuffisant : {article}")
    for article, quantite in commande.items():
        lignes.append((article, quantite))
        stock[article] -= quantite

vendre({"cahier": 10})
try:
    vendre({"cahier": 5, "règle": 4})
except ValueError as erreur:
    print("Refusé :", erreur)

print(stock, total())`}</Code>
      <h3>En JavaScript</h3>
      <Code langue="texte" titre="vente.mjs">{`const stock = { cahier: 40, règle: 3 };
const prix = { cahier: 199, règle: 85 }; // en centimes
const lignes = [];

const total = () => lignes.reduce((t, [a, q]) => t + q * prix[a], 0);

function vendre(commande) {
  // Tout vérifier d'abord, tout modifier ensuite.
  for (const [article, quantité] of Object.entries(commande)) {
    if (stock[article] < quantité) throw new Error(\`stock insuffisant : \${article}\`);
  }
  for (const [article, quantité] of Object.entries(commande)) {
    lignes.push([article, quantité]);
    stock[article] -= quantité;
  }
}

vendre({ cahier: 10 });
try {
  vendre({ cahier: 5, règle: 4 });
} catch (erreur) {
  console.log("Refusé :", erreur.message);
}

console.log(stock, (total() / 100).toFixed(2));`}</Code>
      <p>
        Les trois refusent la seconde vente, gardent 30 cahiers et 3 règles, et trouvent 19.90. En Python et en JavaScript,
        c'est la personne qui programme qui protège le stock : elle parcourt la commande deux fois, et doit y penser à chaque
        opération. En Feron, le langage s'en charge. Et seule la version Feron dit d'où vient le total.
      </p>
      <p className="note">
        Exécutés le 25 décembre 2026 : Feron 0.7.0, Python 3.13.17 et Node.js 26.15.0. Java, C#, Go, Rust, COBOL et Excel n'ont
        pas été essayés ici. Ce qui est dit d'eux vient de leur documentation.
      </p>

      <h2>Expliquer un résultat</h2>
      <p>
        <Link href="/docs/pourquoi">pourquoi</Link> est une instruction de Feron : la réponse est un texte, que l'on peut
        afficher ou garder.
      </p>
      <ul>
        <li>
          Excel montre les cellules dont dépend une formule, avec{" "}
          <a href="https://support.microsoft.com/fr-fr/office/afficher-les-relations-entre-les-formules-et-les-cellules-a59bef2b-3701-46bf-8ff1-d3518771d507">
            Repérer les antécédents
          </a>
. Feron, lui, rédige la chaîne des calculs, avec les valeurs du moment.
        </li>
        <li>
          Python a un <a href="https://docs.python.org/fr/3/library/pdb.html">débogueur pas à pas</a>, et Feron aussi. On y suit
          l'exécution soi-même. <code>pourquoi</code> donne la réponse en une ligne, à montrer telle quelle.
        </li>
      </ul>
      <p>
        À savoir : garder l'histoire des calculs prend un peu de temps, et <code>pourquoi</code> s'arrête à l'entrée d'une
        bibliothèque externe.
      </p>

      <h2>Tenir une règle</h2>
      <p>
        <code>toujours</code> recalcule une formule à chaque lecture, comme un tableur. Une valeur ne peut donc pas être en
        retard sur les autres.
      </p>
      <ul>
        <li>
          Python fait de même dans une classe, avec{" "}
          <a href="https://docs.python.org/3/library/functions.html#property">property</a>, et JavaScript avec un{" "}
          <a href="https://developer.mozilla.org/fr/docs/Web/JavaScript/Reference/Functions/get">accesseur get</a>.
        </li>
        <li>En Feron, une variable ordinaire suffit, et lui donner une autre valeur est une erreur.</li>
      </ul>

      <h2>Annuler une opération à moitié faite</h2>
      <p>
        <code>tout ou rien</code> remet les variables, les listes et les objets en mémoire. Il ne reprend ni un fichier écrit,
        ni un message envoyé.
      </p>
      <p>
        Une base de données sait annuler ce qu'elle contient. Python l'offre avec{" "}
        <a href="https://docs.python.org/3/library/sqlite3.html">sqlite3</a>, Java avec les{" "}
        <a href="https://docs.oracle.com/javase/tutorial/jdbc/basics/transactions.html">transactions JDBC</a>. Pour des données
        qui doivent survivre au programme, il en faut une, y compris avec Feron : <code>tout ou rien</code> n'annule pas ce qui
        est déjà dans la base.
      </p>

      <h2>Calculer de l'argent</h2>
      <p>
        Un nombre binaire ne sait pas écrire 0,10 exactement. Voici ce que chaque langage propose sans bibliothèque à ajouter.
      </p>
      <Tableau titres={["Langage", "Pour un montant exact", "Source"]} lignes={ARGENT} />
      <p>
        Feron a fait le choix le plus prudent, celui de Java aussi : il n'arrondit jamais sans qu'on le demande. Et{" "}
        <code>exact</code> fait partie du langage, sans rien importer.
      </p>

      <h2>Des messages en français</h2>
      <p>
        Les mots, les erreurs et la documentation de Feron sont écrits en français. Ailleurs, les mots du langage sont en
        anglais, mais tout ne l'est pas : la{" "}
        <a href="https://learn.microsoft.com/en-us/dotnet/core/tools/dotnet-environment-variables">commande dotnet</a> parle
        français, la documentation de Python est en partie traduite, et les fonctions d'Excel ont des noms français.
      </p>
      <p>
        La personne qui connaît la règle de paie ou de remise peut donc relire le programme elle-même, et comprendre une erreur
        sans la traduire.
      </p>

      <h2>Feron travaille avec ce que vous avez</h2>
      <p>Choisir Feron n'oblige pas à abandonner le reste.</p>
      <ul>
        <li>
          <strong>Les bibliothèques de Python.</strong> NumPy, pandas ou Matplotlib{" "}
          <Link href="/docs/bibliotheques-approuvees">s'importent dans un programme Feron</Link>. Python est compris dans les
          fichiers à télécharger.
        </li>
        <li>
          <strong>Vos fichiers .py.</strong> Placés dans le dossier du projet, ils s'importent aussi.
        </li>
        <li>
          <strong>Les fichiers COBOL.</strong> Un module <Link href="/docs/cobol">les lit et les écrit</Link> à partir de leur
          description. Il est expérimental.
        </li>
        <li>
          <strong>Ce que vous savez.</strong> Conditions, boucles, fonctions et classes sont là.{" "}
          <Link href="/docs/depuis-python">La table de traduction</Link> depuis Python tient sur une page.
        </li>
      </ul>

      <h2>Où en est Feron</h2>
      <p>
        Feron est en version 0 et avance vite : des mots peuvent encore changer avant la version 1. Pour une activité critique,
        gardez une copie de la version que vous employez et lisez les <Link href="/docs/nouveautes">nouveautés</Link> avant d'en
        changer. Les programmes tournent sous Windows, Linux et macOS ; les fenêtres de Feron UI et Feron IDE sont pour Windows.
        Il ne crée pas d'application pour téléphone.
      </p>
      <p>
        Côté vitesse, sur nos programmes lancés à froid, il passe devant Python ou fait jeu égal ; à chaud, Python garde
        l'avantage sur quelques-uns, comme les objets. Les <Link href="/docs/mesures">mesures</Link> donnent tous les chiffres.
      </p>

      <h2>Ce que nous n'avons pas comparé</h2>
      <p>
        Le temps pour écrire un programme, le nombre d'erreurs évitées, la facilité de relecture : nous ne les avons pas
        mesurés. Une erreur sur cette page ? <a href="https://github.com/fwinflo2-maker/feron/issues">Signalez-la</a>, avec un lien
        vers la documentation du langage.
      </p>
    </>
  );
}
