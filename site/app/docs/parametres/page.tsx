import type { Metadata } from "next";
import { Essai } from "@/components/Console";
import { Fautes } from "../_fautes";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Paramètres et arguments",
  description: "Valeurs par défaut, arguments nommés, nombre libre d'arguments et types indicatifs en Feron.",
};

const SORTES = [
  ["`f(a)`", "Obligatoire", "`f(1)` ou `f(a=1)`"],
  ["`f(a=0)`", "Facultatif, avec une valeur par défaut", "`f()`, `f(1)` ou `f(a=1)`"],
  ["`f(*reste)`", "Tous les arguments sans nom en surplus, dans un tuple", "`f(1, 2, 3)`"],
  ["`f(*, a)`", "Tout ce qui suit l'étoile se donne par son nom", "`f(a=1)`"],
  ["`f(**options)`", "Tous les arguments nommés en surplus, dans un dictionnaire", "`f(couleur=\"rouge\")`"],
];

export default function Parametres() {
  return (
    <>
      <h1>Paramètres et arguments</h1>
      <p className="chapo">
        Un paramètre est un nom dans la définition d'une fonction. Un argument est la valeur donnée à l'appel.
      </p>

      <h2>À quoi ça sert</h2>
      <p>
        Une bonne liste de paramètres rend une fonction facile à appeler : l'essentiel d'abord, les réglages rares ensuite, avec
        une valeur par défaut. Les arguments nommés disent ce que chaque valeur représente.
      </p>

      <h2>En résumé</h2>
      <Tableau titres={["Définition", "Paramètre", "Appel"]} lignes={SORTES} />

      <h2>Donner un argument par son nom</h2>
      <p>
        Les arguments se placent dans l'ordre des paramètres, ou se donnent par leur nom, dans l'ordre que l'on veut.
        Les arguments sans nom viennent toujours en premier.
      </p>
      <Essai>{`fonction virement(de, vers, montant):
    afficher(f"{montant} F de {de} vers {vers}")

virement("Awa", "Boris", 5000)
virement(montant=5000, vers="Boris", de="Awa")
virement("Awa", vers="Boris", montant=5000)`}</Essai>
      <p>Un nom inconnu, un argument en double ou un argument oublié est une erreur.</p>
      <Essai>{'fonction virement(de, vers, montant):\n    afficher(montant)\n\nvirement("Awa", "Boris", somme=5000)'}</Essai>

      <h2>Les valeurs par défaut</h2>
      <p>Un paramètre avec une valeur par défaut est facultatif. Il se place après les paramètres obligatoires.</p>
      <Essai>{`fonction prix_final(prix, remise=0, livraison=1000):
    retourner prix - prix * remise / 100 + livraison

afficher(prix_final(20000))
afficher(prix_final(20000, 10))
afficher(prix_final(20000, livraison=0))`}</Essai>
      <h3>Le piège de la liste par défaut</h3>
      <p>
        En développement, pour la prochaine version : une liste, un dictionnaire ou un appel par défaut sera refait à
        chaque appel, et ce piège disparaîtra. Ce qui suit décrit la version que vous téléchargez.
      </p>
      <p>
        La valeur par défaut est calculée une seule fois, à la définition. Une liste par défaut est donc la même à
        chaque appel :
      </p>
      <Essai>{`fonction ranger(objet, boîte=[]):
    boîte.ajouter(objet)
    retourner boîte

afficher(ranger("clé"))
afficher(ranger("stylo"))`}</Essai>
      <p>
        Pour obtenir une liste neuve, prenez <code>rien</code> par défaut et créez la liste dans la fonction.
      </p>
      <Essai>{`fonction ranger(objet, boîte=rien):
    si boîte == rien:
        boîte = []
    boîte.ajouter(objet)
    retourner boîte

afficher(ranger("clé"))
afficher(ranger("stylo"))`}</Essai>

      <h2>Un nombre libre d'arguments</h2>
      <p>
        Une étoile rassemble les arguments sans nom dans un tuple. Deux étoiles rassemblent les arguments nommés dans un
        dictionnaire.
      </p>
      <Essai>{`fonction moyenne(*notes):
    retourner somme(notes) / longueur(notes)

fonction balise(nom, **attributs):
    détails = [f'{clé}="{valeur}"' pour clé, valeur dans attributs.éléments()]
    retourner f"<{' '.joindre([nom] + détails)}>"

afficher(moyenne(12, 15, 9))
afficher(balise("image", source="logo.png", largeur=200))`}</Essai>

      <h2>Déplier une collection dans un appel</h2>
      <p>
        À l'appel, les mêmes signes font l'inverse : une liste devient une suite d'arguments, un dictionnaire devient
        des arguments nommés.
      </p>
      <Essai>{`fonction virement(de, vers, montant):
    afficher(f"{montant} F de {de} vers {vers}")

personnes = ["Awa", "Boris"]
virement(*personnes, montant=5000)

ordre = {"de": "Boris", "vers": "Chantal", "montant": 800}
virement(**ordre)
afficher(*[1, 2, 3], séparateur=" - ")`}</Essai>

      <h2>Imposer le nom</h2>
      <p>
        Après une étoile seule, les paramètres se donnent uniquement par leur nom. L'appel reste clair quand une
        fonction a des options.
      </p>
      <Essai>{`fonction chercher(mot, texte_lu, *, ignorer_majuscules=faux):
    si ignorer_majuscules:
        retourner mot.minuscules() dans texte_lu.minuscules()
    retourner mot dans texte_lu

afficher(chercher("feron", "Le langage Feron", ignorer_majuscules=vrai))
chercher("feron", "Le langage Feron", vrai)`}</Essai>

      <h2>Indiquer les types</h2>
      <p>
        On peut noter le type attendu de chaque paramètre, et celui du résultat après <code>{"->"}</code>. Ces
        indications aident à lire la fonction. Feron ne les vérifie pas.
      </p>
      <Essai>{`fonction répéter(mot: texte, fois: entier = 2) -> texte:
    retourner mot * fois

répéter("bravo ", 3)`}</Essai>

      <h2>Un exemple réaliste : une fonction de tableau</h2>
      <p>
        Les colonnes sont en nombre libre, les options se donnent par leur nom.
      </p>
      <Essai>{`fonction tableau(titre, *lignes, largeur=10, trait="-"):
    afficher(titre)
    colonnes = maximum([longueur(l) pour l dans lignes])
    afficher(trait * (largeur * colonnes))
    pour ligne dans lignes:
        afficher("".joindre([f"{texte(c):<10}"[:largeur] pour c dans ligne]))

tableau("Stock", ("pain", 20), ("lait", 4))
tableau("Villes", ("Douala", "Littoral", 237), trait="=", largeur=9)`}</Essai>

      <Fautes
        liste={[
          {
            titre: "Placer un argument nommé en premier",
            code: `fonction aire(largeur, hauteur):
    retourner largeur * hauteur

aire(largeur=3, 4)`,
            message: `Erreur de syntaxe : une valeur sans nom ne peut pas suivre une valeur nommée
  --> programme.fe, ligne 4, colonne 17
  |
4 | aire(largeur=3, 4)
  |                 ^
  = aide : placez les valeurs nommées à la fin`,
            texte: "Les arguments sans nom viennent d'abord. Écrivez `aire(3, hauteur=4)`.",
          },
          {
            titre: "Placer un paramètre obligatoire en dernier",
            code: `fonction prix(remise=0, montant):
    retourner montant - remise`,
            message: `Erreur de syntaxe : « montant » a besoin d'une valeur par défaut
  --> programme.fe, ligne 1, colonne 25
  |
1 | fonction prix(remise=0, montant):
  |                         ^^^^^^^
  = aide : les paramètres obligatoires viennent avant les facultatifs`,
            texte: "Les paramètres qui ont une valeur par défaut se placent après les autres.",
          },
          {
            titre: "Donner deux fois la même valeur",
            code: `fonction aire(largeur, hauteur):
    retourner largeur * hauteur

aire(3, largeur=4)`,
            message: `Erreur de type : aire() reçoit deux fois « largeur »
  --> programme.fe, ligne 4, colonne 1
  |
4 | aire(3, largeur=4)
  | ^^^^`,
            texte: "Le premier argument remplit déjà `largeur`.",
          },
        ]}
      />
    </>
  );
}
