import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";
import { Fautes } from "../_fautes";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Classes et objets",
  description: "Créer ses propres types en Feron : attributs, méthodes, héritage, propriétés et méthodes spéciales.",
};

const SPECIALES = [
  ["`__créer__`", "`__init__`", "`Classe(...)` : prépare le nouvel objet"],
  ["`__texte__`", "`__str__`", "`afficher(o)`, `texte(o)`, `f\"{o}\"`"],
  ["`__représentation__`", "`__repr__`", "L'objet dans une liste ou dans la console"],
  ["`__longueur__`", "`__len__`", "`longueur(o)`"],
  ["`__booléen__`", "`__bool__`", "`si o:`"],
  ["`__appeler__`", "`__call__`", "`o(...)`"],
  ["`__parcourir__`", "`__iter__`", "`pour x dans o:` ; donne une collection à parcourir"],
  ["`__contient__`", "`__contains__`", "`x dans o`"],
  ["`__élément__`", "`__getitem__`", "`o[clé]`"],
  ["`__changer_élément__`", "`__setitem__`", "`o[clé] = valeur`"],
  ["`__retirer_élément__`", "`__delitem__`", "`supprimer o[clé]`"],
  ["`__entrer__`", "`__enter__`", "Le début d'un bloc `avec`"],
  ["`__sortir__`", "`__exit__`", "La fin d'un bloc `avec`"],
  ["`__égal__`", "`__eq__`", "`a == b`"],
  ["`__inférieur__`", "`__lt__`", "`a < b`, `trier`, `minimum`, `maximum`"],
  ["`__plus__`", "`__add__`", "`a + b`"],
  ["`__moins__`", "`__sub__`", "`a - b`"],
  ["`__fois__`", "`__mul__`", "`a * b`"],
  ["`__divisé__`", "`__truediv__`", "`a / b`"],
  ["`__opposé__`", "`__neg__`", "`-a`"],
];

export default function Classes() {
  return (
    <>
      <h1>Classes et objets</h1>
      <p className="chapo">
        Une classe réunit des valeurs et les fonctions qui les utilisent. Chaque objet créé à partir d'elle a ses propres
        valeurs.
      </p>

      <h2>À quoi ça sert</h2>
      <p>
        Une classe est utile quand des valeurs vont toujours ensemble et que des règles les protègent : un compte et son solde, un
        produit et son stock, un joueur et sa position. Le reste du programme emploie l'objet sans connaître ses détails.
      </p>

      <h2>Une première classe</h2>
      <p>
        Les fonctions écrites dans une classe sont ses méthodes. Leur premier paramètre, <code>soi</code>, est l'objet
        lui-même. <code>__créer__</code> est appelée à la création de l'objet et range ses valeurs, appelées attributs.
      </p>
      <Essai>{`classe Compte:
    fonction __créer__(soi, titulaire, solde=0):
        soi.titulaire = titulaire
        soi.solde = solde

    fonction déposer(soi, montant):
        soi.solde += montant

    fonction décrire(soi):
        retourner f"{soi.titulaire} : {soi.solde} F"

awa = Compte("Awa", 500)
boris = Compte("Boris")
awa.déposer(250)
afficher(awa.décrire())
afficher(boris.décrire(), awa.solde)`}</Essai>
      <p>
        On lit et on modifie un attribut avec un point : <code>awa.solde</code>. À l'appel, <code>soi</code> n'est pas
        écrit : <code>awa.déposer(250)</code> le donne tout seul. Le nom <code>soi</code> est une habitude, pas un mot du
        langage ; gardez-le pour que vos programmes restent faciles à lire.
      </p>

      <h2>Les attributs de classe</h2>
      <p>
        Une variable écrite directement dans la classe est commune à tous les objets. Affectée à travers un objet, elle
        ne change que pour lui.
      </p>
      <Essai>{`classe Ticket:
    monnaie = "F"
    nombre = 0

    fonction __créer__(soi, montant):
        soi.montant = montant
        Ticket.nombre += 1

a, b = Ticket(150), Ticket(600)
b.monnaie = "€"
afficher(a.montant, a.monnaie, "-", b.montant, b.monnaie)
Ticket.nombre`}</Essai>

      <h2>Hériter d'une classe</h2>
      <p>
        <code>classe Chien(Animal)</code> reprend tout ce que sait faire <code>Animal</code>, puis ajoute ou remplace des
        méthodes. <code>parent()</code> appelle la méthode de la classe de départ.
      </p>
      <Essai>{`classe Animal:
    fonction __créer__(soi, nom):
        soi.nom = nom

    fonction crier(soi):
        retourner "..."

    fonction présenter(soi):
        retourner f"{soi.nom} fait {soi.crier()}"

classe Chien(Animal):
    fonction crier(soi):
        retourner "ouaf"

classe Chiot(Chien):
    fonction __créer__(soi, nom, mois):
        parent().__créer__(nom)
        soi.mois = mois

    fonction crier(soi):
        retourner parent().crier() + " (petit)"

pour animal dans [Animal("Ombre"), Chien("Rex"), Chiot("Kiki", 4)]:
    afficher(animal.présenter())

est_un(Chiot("Kiki", 4), Animal)`}</Essai>
      <p>
        Une classe peut hériter de plusieurs classes, séparées par des virgules. Une méthode est cherchée dans la classe,
        puis dans ses parents, de gauche à droite, dans le même ordre qu'en Python.
      </p>

      <h2>Les propriétés</h2>
      <p>
        <code>@propriété</code> transforme une méthode en valeur calculée : on la lit comme un attribut, sans
        parenthèses. On ne peut pas lui affecter une valeur.
      </p>
      <Essai>{`classe Rectangle:
    fonction __créer__(soi, largeur, hauteur):
        soi.largeur = largeur
        soi.hauteur = hauteur

    @propriété
    fonction aire(soi):
        retourner soi.largeur * soi.hauteur

r = Rectangle(3, 4)
r.largeur = 10
afficher(r.aire)
r.aire = 5`}</Essai>

      <h2>Les méthodes sans objet</h2>
      <p>
        <code>@statique</code> range dans la classe une fonction qui n'a pas besoin d'objet. <code>@de_classe</code> donne
        la classe elle-même en premier paramètre ; elle sert surtout à créer un objet d'une autre façon.
      </p>
      <Essai>{`classe Durée:
    fonction __créer__(soi, minutes):
        soi.minutes = minutes

    @de_classe
    fonction depuis_texte(classe_reçue, écriture):
        heures, minutes = écriture.séparer("h")
        retourner classe_reçue(entier(heures) * 60 + entier(minutes))

    @statique
    fonction valide(écriture):
        retourner "h" dans écriture

afficher(Durée.valide("2h15"), Durée.valide("135"))
Durée.depuis_texte("2h15").minutes`}</Essai>

      <h2>Les méthodes spéciales</h2>
      <p>
        Certaines méthodes ont un nom réservé, entouré de deux tirets bas. Feron les appelle lui-même quand l'objet est
        affiché, additionné, comparé ou parcouru.
      </p>
      <Essai>{`classe Vecteur:
    fonction __créer__(soi, x, y):
        soi.x = x
        soi.y = y

    fonction __plus__(soi, autre):
        retourner Vecteur(soi.x + autre.x, soi.y + autre.y)

    fonction __égal__(soi, autre):
        retourner soi.x == autre.x et soi.y == autre.y

    fonction __représentation__(soi):
        retourner f"Vecteur({soi.x}, {soi.y})"

total = Vecteur(1, 2) + Vecteur(3, 4)
afficher(total, total == Vecteur(4, 6))
[total, Vecteur(0, 0)]`}</Essai>
      <p>
        Sans ces méthodes, un objet s'affiche sous la forme <code>{"<objet Vecteur>"}</code> et n'est égal qu'à lui-même.
      </p>
      <h3>Se comporter comme une collection</h3>
      <Essai>{`classe Bibliothèque:
    fonction __créer__(soi):
        soi.livres = {}

    fonction __changer_élément__(soi, titre, auteur):
        soi.livres[titre] = auteur

    fonction __élément__(soi, titre):
        retourner soi.livres[titre]

    fonction __contient__(soi, titre):
        retourner titre dans soi.livres

    fonction __longueur__(soi):
        retourner longueur(soi.livres)

    fonction __parcourir__(soi):
        retourner trier(soi.livres.clés())

b = Bibliothèque()
b["Une vie de boy"] = "Ferdinand Oyono"
b["Balafon"] = "Engelbert Mveng"
afficher(longueur(b), "Balafon" dans b, b["Balafon"])
pour titre dans b:
    afficher(titre)`}</Essai>
      <h3>La liste, en Feron et en Python</h3>
      <Tableau titres={["Feron", "Python", "Appelée par"]} lignes={SPECIALES} />
      <p>
        Le nom Python fonctionne aussi. Il est nécessaire pour les méthodes qui n'ont pas de nom français, comme{" "}
        <code>__le__</code> pour <code>{"<="}</code> ou <code>__pow__</code> pour <code>**</code>.{" "}
        <code>__inférieur__</code> suffit pour <code>{"<"}</code>, <code>{">"}</code> et les tris, mais pas pour{" "}
        <code>{"<="}</code>.
      </p>

      <p>
        Le résultat doit avoir le bon type : <code>__booléen__</code> donne <code>vrai</code> ou <code>faux</code>,{" "}
        <code>__longueur__</code> un entier, <code>__texte__</code> un texte.
      </p>

      <h2>Retirer un attribut</h2>
      <p>
        <code>supprimer objet.attribut</code> retire un attribut. Lire un attribut absent est une erreur d'attribut.
      </p>
      <Essai>{'classe Carte:\n    rien\n\nc = Carte()\nc.code = 1234\nafficher(c.code)\nsupprimer c.code\nc.code'}</Essai>

      <h2>Quand écrire une classe</h2>
      <p>
        Quand plusieurs fonctions se passent toujours les mêmes valeurs, une classe les réunit. Pour quelques valeurs
        sans action, un tuple ou un dictionnaire suffit. Pour vos propres erreurs, voir{" "}
        <Link href="/docs/exceptions">Gérer les erreurs</Link>.
      </p>

      <h2>Un exemple réaliste : un compte qui garde son histoire</h2>
      <p>
        Les règles sont au même endroit : on ne peut ni déposer un montant négatif, ni retirer plus que le solde.
      </p>
      <Essai>{`classe Compte:
    fonction __créer__(soi, titulaire):
        soi.titulaire = titulaire
        soi.opérations = []

    @propriété
    fonction solde(soi):
        retourner somme(soi.opérations)

    fonction déposer(soi, montant):
        si montant <= 0:
            échouer(ErreurValeur("un dépôt est positif"))
        soi.opérations.ajouter(montant)

    fonction retirer(soi, montant):
        si montant > soi.solde:
            échouer(ErreurValeur(f"solde insuffisant : {soi.solde} F"))
        soi.opérations.ajouter(-montant)

    fonction __texte__(soi):
        retourner f"{soi.titulaire} : {soi.solde} F en {longueur(soi.opérations)} opérations"

compte = Compte("Awa")
compte.déposer(5000)
compte.retirer(1200)
essayer:
    compte.retirer(10000)
sauf ErreurValeur comme e:
    afficher("Refusé :", e)
afficher(compte)`}</Essai>

      <Fautes
        liste={[
          {
            titre: "Oublier soi dans une méthode",
            code: `classe Chat:
    fonction miauler():
        afficher("miaou")

Chat().miauler()`,
            message: `Erreur de type : miauler() n'attend aucune valeur, 1 reçue
  --> programme.feron, ligne 5, colonne 8
  |
5 | Chat().miauler()
  |        ^^^^^^^`,
            texte: "L'objet est donné en premier : écrivez `fonction miauler(soi):`.",
          },
          {
            titre: "Oublier soi. devant un attribut",
            code: `classe Compte:
    fonction __créer__(soi, solde):
        soi.solde = solde

    fonction lire(soi):
        retourner solde

Compte(100).lire()`,
            message: `Erreur de nom : le nom « solde » n'est pas défini
  --> programme.feron, ligne 6, colonne 19
  |
6 |         retourner solde
  |                   ^^^^^
  = aide : donnez-lui d'abord une valeur : solde = ...
  = dans lire(), appelée à la ligne 8`,
            texte: "Un attribut se lit toujours à travers l'objet : `soi.solde`.",
          },
          {
            titre: "Se tromper dans le nom d'un attribut",
            code: `classe Compte:
    fonction __créer__(soi, solde):
        soi.solde = solde

afficher(Compte(100).sold)`,
            message: `Erreur d'attribut : un objet Compte n'a pas d'attribut « sold »
  --> programme.feron, ligne 5, colonne 22
  |
5 | afficher(Compte(100).sold)
  |                      ^^^^
  = aide : vouliez-vous écrire « solde » ?`,
            texte: "Le message donne la classe et le nom demandé.",
          },
        ]}
      />
    </>
  );
}
