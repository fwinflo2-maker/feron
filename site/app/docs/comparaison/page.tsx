import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Essai } from "@/components/Console";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Feron et les autres langages",
  description:
    "Feron comparé à Python, JavaScript, Java, C#, Go, Rust, COBOL et Excel : expliquer un résultat, tenir une règle, annuler, calculer juste, et quand choisir autre chose.",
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

const AILLEURS = [
  ["L'analyse de données, l'apprentissage automatique, un grand choix de bibliothèques", "Python", source("Domaines", "https://www.python.org/about/apps/")],
  ["Une page web qui réagit, ou le même langage sur le serveur", "JavaScript", source("Présentation", "https://developer.mozilla.org/fr/docs/Web/JavaScript")],
  ["Une application Android", "Kotlin ou Java", source("Android", "https://developer.android.com/guide/components/fundamentals")],
  ["Une application pour Android, iOS, macOS et Windows à la fois", "C#", source(".NET MAUI", "https://learn.microsoft.com/fr-fr/dotnet/maui/what-is-maui")],
  ["Un service réseau, beaucoup de tâches en même temps", "Go", source("go.dev", "https://go.dev/")],
  ["La vitesse et le contrôle de la mémoire, un appareil embarqué", "Rust", source("rust-lang.org", "https://www.rust-lang.org/fr")],
  ["Un tableau que des collègues remplissent à la main", "Excel", ""],
];

export default function Comparaison() {
  return (
    <>
      <h1>Feron et les autres langages</h1>
      <p className="chapo">
        Feron est fait pour des programmes de gestion qui rendent des comptes. Voici ce qu'il apporte sur ce terrain, ce que
        d'autres font déjà, et quand les choisir.
      </p>
      <p>
        Vous cherchez surtout les limites ? Allez à <a href="#quand-choisir-un-autre-langage">Quand choisir un autre langage</a>.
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
        Les trois refusent la seconde vente, gardent 30 cahiers et 3 règles, et trouvent 19.90. Les versions Python et
        JavaScript sont tout aussi justes : elles vérifient tout avant de modifier quoi que ce soit. C'est une bonne méthode,
        que l'on doit suivre soi-même à chaque opération. Elles ne disent pas d'où vient le total ; il faudrait l'écrire.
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
          . Pour un petit tableau, c'est souvent plus direct.
        </li>
        <li>
          Python a un <a href="https://docs.python.org/fr/3/library/pdb.html">débogueur pas à pas</a>, et Feron aussi. On y suit
          l'exécution soi-même ; il ne rédige pas d'explication.
        </li>
      </ul>
      <p>
        La limite : <code>pourquoi</code> ralentit le programme, et ne voit pas l'intérieur d'une bibliothèque externe.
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
        Python, Java, C# et COBOL savent donc compter l'argent au centime. Feron a fait le même choix que Java : il n'arrondit pas
        sans qu'on le demande.
      </p>

      <h2>Des messages en français</h2>
      <p>
        Les mots, les erreurs et la documentation de Feron sont écrits en français. Ailleurs, les mots du langage sont en
        anglais, mais tout ne l'est pas : la{" "}
        <a href="https://learn.microsoft.com/en-us/dotnet/core/tools/dotnet-environment-variables">commande dotnet</a> parle
        français, la documentation de Python est en partie traduite, et les fonctions d'Excel ont des noms français.
      </p>
      <p>
        Le revers : un collègue qui ne lit pas le français aura du mal avec un programme Feron, et peu de forums en parlent.
      </p>

      <h2 id="quand-choisir-un-autre-langage">Quand choisir un autre langage</h2>
      <Tableau titres={["Vous voulez surtout", "Regardez plutôt", "Pour en savoir plus"]} lignes={AILLEURS} />
      <p>Et, quel que soit le projet :</p>
      <ul>
        <li>
          <strong>La maturité.</strong> Feron est en version 0. Sa syntaxe peut encore changer : n'en faites pas dépendre une
          activité critique.
        </li>
        <li>
          <strong>L'entraide et l'emploi.</strong> Très peu de gens écrivent en Feron. Pour trouver un travail, un collègue ou
          une réponse, un langage répandu est le bon choix.
        </li>
        <li>
          <strong>La vitesse.</strong> Feron est interprété. Nos <Link href="/docs/mesures">mesures</Link>, faites sur neuf
          petits programmes avec Python et JavaScript, montrent aussi où il perd.
        </li>
        <li>
          <strong>Le mobile.</strong> Feron ne crée pas d'application pour téléphone, et ses fenêtres sont pour Windows.
        </li>
        <li>
          <strong>Les bibliothèques.</strong> Feron importe celles de Python, qui doit alors être présent. Si votre projet repose
          surtout sur elles, écrivez-le en Python.
        </li>
      </ul>

      <h2>Ce que nous n'avons pas comparé</h2>
      <p>
        Le temps pour écrire un programme, le nombre d'erreurs évitées, la facilité de relecture : nous ne les avons pas
        mesurés. Une erreur sur cette page ? <a href="https://github.com/fwinflo2-maker/feron/issues">Signalez-la</a>, avec un lien
        vers la documentation du langage.
      </p>
    </>
  );
}
