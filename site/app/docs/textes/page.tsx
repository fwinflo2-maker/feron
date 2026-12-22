import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";
import { Fautes } from "../_fautes";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Textes et formats",
  description: "Écrire, découper, transformer et mettre en forme des textes en Feron, avec les textes formatés f\"...\".",
};

const FORMATS = [
  ["`.2f`", "Deux décimales", "`1234.5` donne `1234.50`"],
  ["`,.2f`", "Milliers séparés par une virgule", "`1,234.50`"],
  ["`_.1f`", "Milliers séparés par un tiret bas", "`1_234.5`"],
  ["`1 .2f`", "Milliers séparés par une espace, après une largeur", "`1 234.50`"],
  ["`.1%`", "Pourcentage", "`0.256` donne `25.6%`"],
  ["`05`", "Complété par des zéros sur 5 caractères", "`42` donne `00042`"],
  ["`+`", "Signe toujours écrit", "`42` donne `+42`"],
  ["`x`, `b`, `o`", "Entier en base 16, 2 ou 8", "`42` donne `2a`, `101010`, `52`"],
  ["`e`", "Notation scientifique", "`1.234500e+03`"],
  ["`>8`, `<8`, `^8`", "Aligné à droite, à gauche ou centré sur 8 caractères", "`Awa` donne cinq espaces puis `Awa` avec `>8`"],
  ["`*^9`", "Centré, complété par le caractère placé devant", "`***Awa***`"],
];

const SEQUENCES = [
  ["`\\n`", "Nouvelle ligne"],
  ["`\\t`", "Tabulation"],
  ["`\\r`", "Retour au début de la ligne"],
  ["`\\\"` et `\\'`", "Un guillemet"],
  ["`\\\\`", "Une barre inversée"],
  ["`\\u{e9}`", "Un caractère Unicode, ici é"],
];

export default function Textes() {
  return (
    <>
      <h1>Textes et formats</h1>
      <p className="chapo">Écrire un texte, y placer des valeurs, le découper et le transformer.</p>

      <h2>À quoi ça sert</h2>
      <p>
        Les textes servent à communiquer : un message, une ligne de rapport, un nom de fichier, une réponse tapée au clavier.
        Les textes formatés, précédés de <code>f</code>, sont la façon la plus lisible d'y placer des nombres et des noms.
      </p>

      <h2>Écrire un texte</h2>
      <p>
        Un texte s'écrit entre guillemets doubles ou simples, au choix. <code>+</code> assemble deux textes,{" "}
        <code>*</code> répète un texte.
      </p>
      <Essai>{`afficher("L'aile " + 'du "F"')\nafficher("-" * 20)`}</Essai>
      <h3>Sur plusieurs lignes</h3>
      <p>Trois guillemets ouvrent un texte qui continue jusqu'aux trois guillemets suivants, retours à la ligne compris.</p>
      <Essai>{'message = """Bonjour Awa,\nvotre commande est prête."""\nafficher(message)\nlongueur(message)'}</Essai>
      <h3>Les caractères spéciaux</h3>
      <p>Une barre inversée introduit un caractère difficile à taper.</p>
      <Tableau titres={["Écriture", "Caractère"]} lignes={SEQUENCES} />
      <p>
        Un texte brut, précédé de <code>r</code>, garde ses barres telles quelles. C'est commode pour un chemin Windows
        ou une expression régulière.
      </p>
      <Essai>{'afficher("un\\tdeux")\nafficher(r"C:\\nouveau\\textes")'}</Essai>

      <h2>Placer des valeurs dans un texte</h2>
      <p>
        Un texte formaté commence par <code>f</code>. Ce qui est entre accolades est calculé, puis remplacé par sa
        valeur. N'importe quelle expression convient.
      </p>
      <Essai>{`nom = "Awa"
notes = [16, 12, 15]
afficher(f"{nom} a {longueur(notes)} notes, la meilleure est {maximum(notes)}.")`}</Essai>
      <p>
        Pour écrire une accolade, doublez-la. À l'intérieur des accolades, employez l'autre sorte de guillemets.
      </p>
      <Essai>{`prix = {"pain": 150}
afficher(f"Le pain coûte {prix['pain']} F, et {{ceci}} reste entre accolades.")`}</Essai>

      <h3>Choisir la présentation</h3>
      <p>Après un deux-points vient le format : nombre de décimales, largeur, alignement.</p>
      <Essai>{`total = 1234567.891
afficher(f"{total:.2f}")
afficher(f"{total:1 .2f}")
afficher(f"{0.256:.1%}")

pour article, prix dans [("pain", 150), ("lait", 600), ("huile", 1450)]:
    afficher(f"{article:<8}{prix:>6}")`}</Essai>
      <Tableau titres={["Format", "Effet", "Exemple"]} lignes={FORMATS} />
      <p>
        L'ordre des éléments est : caractère de remplissage, alignement, signe, largeur, séparateur de milliers,
        précision, type. Un format qui ne convient pas à la valeur est une erreur.
      </p>
      <Essai>{'nom = "Awa"\nf"{nom:.2f}"'}</Essai>

      <h2>Lire une partie d'un texte</h2>
      <p>
        Un texte se lit comme une liste de caractères : la première position est 0, <code>-1</code> désigne le dernier.
        Les <Link href="/docs/comprehensions">tranches</Link> en prennent un morceau. Un caractère accentué compte pour
        un.
      </p>
      <Essai>{'mot = "Feron"\nafficher(mot[0], mot[-1], mot[1:4], mot[::-1])\nafficher(longueur("été"), "er" dans mot)'}</Essai>

      <h2>Transformer un texte</h2>
      <p>
        Un texte ne change jamais : chaque méthode en donne un nouveau. La liste complète est dans{" "}
        <Link href="/docs/fonctions-fournies">Fonctions fournies</Link>.
      </p>
      <Essai>{`saisie = "  mangue, papaye , ananas "
fruits = [f.nettoyer() pour f dans saisie.séparer(",")]
afficher(fruits)
afficher(" et ".joindre(fruits))
afficher("rouge vif".remplacer("vif", "sombre").majuscules())
"photo.png".finit_par(".png")`}</Essai>

      <h2>Mélanger textes et nombres</h2>
      <p>
        <code>+</code> n'assemble pas un texte et un nombre. Trois solutions : un texte formaté, une conversion avec{" "}
        <code>texte</code>, ou une virgule dans <code>afficher</code>.
      </p>
      <Essai>{'prix = 25\nafficher(f"Prix : {prix}")\nafficher("Prix : " + texte(prix))\nafficher("Prix :", prix)\nafficher("Prix : " + prix)'}</Essai>
      <p>
        <code>afficher</code> accepte deux options : <code>séparateur</code>, placé entre les valeurs, et{" "}
        <code>fin</code>, écrit à la place du retour à la ligne.
      </p>
      <Essai>{'afficher(22, 12, 2026, séparateur="/")\npour n dans [3, 2, 1]:\n    afficher(n, fin="... ")\nafficher("partez !")'}</Essai>

      <h2>Un exemple réaliste : une facture alignée</h2>
      <p>
        Les largeurs alignent les colonnes, le format des nombres reste le même partout.
      </p>
      <Essai>{`articles = [("Cahier", 12, 350), ("Stylo", 30, 125.5), ("Sac", 1, 14500)]

afficher(f"{'Article':<10}{'Qté':>5}{'Prix':>12}")
total = 0
pour nom, quantité, prix dans articles:
    montant = quantité * prix
    total += montant
    afficher(f"{nom:<10}{quantité:>5}{montant:>12,.2f}")
afficher(f"{'Total':<15}{total:>12,.2f}")`}</Essai>

      <Fautes
        liste={[
          {
            titre: "Oublier le f",
            code: `prix = 150
afficher("Prix : {prix}")
afficher("Prix : {prix}" + prix)`,
            message: `Prix : {prix}
Erreur de type : « + » ne s'applique pas entre un texte et un entier
  --> programme.feron, ligne 3, colonne 26
  |
3 | afficher("Prix : {prix}" + prix)
  |                          ^
  = aide : convertissez avec texte(...), ou séparez-les : afficher(a, b)`,
            texte: "Sans `f`, les accolades s'affichent telles quelles. Feron ne le signale pas, puisque c'est un texte valable : seule la dernière ligne, qui ajoute un nombre à un texte, échoue ici.",
          },
          {
            titre: "Vouloir modifier un caractère",
            code: `mot = "feron"
mot[0] = "F"`,
            message: `Erreur de type : un texte ne se modifie pas
  --> programme.feron, ligne 2, colonne 5
  |
2 | mot[0] = "F"
  |     ^
  = aide : une liste se modifie : convertissez avec liste(...)`,
            texte: "Un texte ne se modifie pas. Créez-en un nouveau : `\"F\" + mot[1:]`.",
          },
          {
            titre: "Joindre des nombres",
            code: `afficher(", ".joindre([12, 9, 17]))`,
            message: `Erreur de type : joindre() attend des textes, pas un entier
  --> programme.feron, ligne 1, colonne 15
  |
1 | afficher(", ".joindre([12, 9, 17]))
  |               ^^^^^^^
  = aide : convertissez chaque valeur avec texte(...)`,
            texte: "`joindre` attend des textes : `\", \".joindre([texte(n) pour n dans [12, 9, 17]])`.",
          },
          {
            titre: "Ne pas refermer un texte",
            code: `afficher("Bonjour)`,
            message: `Erreur de lecture : ce texte n'est pas refermé avant la fin de la ligne
  --> programme.feron, ligne 1, colonne 10
  |
1 | afficher("Bonjour)
  |          ^^^^^^^^^
  = aide : ajoutez " à la fin du texte`,
            texte: "Le guillemet fermant doit être sur la même ligne. Pour un texte sur plusieurs lignes, employez trois guillemets.",
          },
        ]}
      />
    </>
  );
}
