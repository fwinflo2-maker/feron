import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";
import { Fautes } from "../_fautes";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Gérer les erreurs",
  description: "Rattraper, signaler et créer des erreurs en Feron avec essayer, sauf, finalement et échouer.",
};

const CLASSES = [
  ["`Erreur`", "Toutes les erreurs ci-dessous", "`échouer(\"message\")`"],
  ["`ErreurType`", "Une opération sur un type qui ne convient pas", "`\"a\" + 1`"],
  ["`ErreurValeur`", "Le bon type, mais une valeur impossible", "`entier(\"abc\")`"],
  ["`ErreurNom`", "Un nom sans valeur", "`inconnu`"],
  ["`ErreurCalcul`", "Un calcul impossible ou trop grand", "`1 / 0`"],
  ["`ErreurAccès`", "Une position ou une clé absente", "`[1, 2][9]`"],
  ["`ErreurAttribut`", "Un attribut absent d'un objet", "`objet.absent`"],
  ["`ErreurImport`", "Un module introuvable", "`importer absent`"],
  ["`ErreurFichier`", "Un fichier absent ou refusé", "`ouvrir(\"absent.txt\")`"],
  ["`ErreurLangage`", "Une erreur venue d'une bibliothèque JavaScript, Java, PHP, Ruby ou C#", "`javascript.JSON.parse(\"{\")`"],
  ["`ErreurLimite`", "Trop d'appels imbriqués, ou une valeur trop volumineuse", "Une fonction qui s'appelle sans fin"],
  ["`ErreurPython`", "Une erreur Python qui n'entre dans aucun autre genre", "Selon la bibliothèque"],
];

export default function Exceptions() {
  return (
    <>
      <h1>Gérer les erreurs</h1>
      <p className="chapo">
        Une erreur arrête le programme, sauf s'il a prévu quoi faire. Cette page montre comment la rattraper, la signaler
        et créer la vôtre.
      </p>

      <h2>À quoi ça sert</h2>
      <p>
        Une saisie incorrecte, une clé absente ou un fichier déplacé ne sont pas des fautes de programmation : ce sont des situations
        à prévoir. Rattrapez une erreur quand vous savez quoi faire à la place ; sinon laissez-la arrêter le programme, son
        message vous aidera.
      </p>

      <h2>Rattraper une erreur</h2>
      <p>
        Le bloc <code>essayer</code> contient ce qui peut échouer. En cas d'erreur, Feron passe au bloc{" "}
        <code>sauf</code>, puis continue le programme. <code>comme e</code> donne l'erreur : un objet
        dont <code>e.message</code> contient le texte, et que <code>afficher</code> montre directement.
      </p>
      <Essai>{`pour réponse dans ["42", "quarante"]:
    essayer:
        afficher(entier(réponse) + 1)
    sauf Erreur comme e:
        afficher("Réponse refusée :", e)
afficher("Fin")`}</Essai>

      <h2>Choisir les erreurs à rattraper</h2>
      <p>
        Chaque genre d'erreur a sa classe. Les blocs <code>sauf</code> sont essayés de haut en bas : le premier qui
        convient s'exécute. Entre parenthèses, un même bloc accepte plusieurs genres.
      </p>
      <Essai>{`fonction diviser(a, b):
    essayer:
        retourner entier(a) / entier(b)
    sauf ErreurCalcul:
        retourner "division par zéro"
    sauf (ErreurValeur, ErreurType) comme e:
        retourner f"nombre attendu ({e})"

afficher(diviser("10", "4"))
afficher(diviser("10", "0"))
afficher(diviser("dix", "4"))`}</Essai>
      <Tableau titres={["Classe", "Ce qu'elle désigne", "Exemple"]} lignes={CLASSES} />
      <p>
        Rattrapez le genre précis que vous savez traiter. Un <code>sauf</code> seul, ou <code>sauf Erreur</code>, prend
        tout : il peut cacher une faute de frappe dans votre propre programme.
      </p>
      <p>
        Une faute de syntaxe ne se rattrape pas : elle est trouvée avant que le programme ne commence.
      </p>

      <h2>Toujours terminer proprement</h2>
      <p>
        Le bloc <code>finalement</code> s'exécute dans tous les cas : réussite, erreur rattrapée, erreur non rattrapée ou{" "}
        <code>retourner</code>.
      </p>
      <Essai>{`fonction lire(valeur):
    afficher("ouverture")
    essayer:
        retourner 100 / valeur
    sauf ErreurCalcul:
        retourner 0
    finalement:
        afficher("fermeture")

afficher(lire(4))
afficher(lire(0))`}</Essai>
      <p>
        Pour une ressource que l'on ouvre et que l'on referme, le bloc <Link href="/docs/avec">avec</Link> est plus
        court.
      </p>

      <h2>Signaler une erreur</h2>
      <p>
        <code>échouer</code> arrête la fonction en cours et signale une erreur. Donnez un message, ou une erreur d'un
        genre précis que l'appelant pourra rattraper.
      </p>
      <Essai>{`fonction retirer(solde, montant):
    si montant <= 0:
        échouer(ErreurValeur("le montant doit être positif"))
    si montant > solde:
        échouer(f"il manque {montant - solde} F")
    retourner solde - montant

essayer:
    retirer(500, -5)
sauf ErreurValeur comme e:
    afficher("Montant refusé :", e)

retirer(500, 800)`}</Essai>

      <h2>Créer ses propres erreurs</h2>
      <p>
        Une erreur personnelle est une classe qui hérite de <code>Erreur</code>. Elle peut porter des valeurs utiles à
        celui qui la rattrape. L'appel <code>parent().__créer__(message)</code> fixe le message affiché.
      </p>
      <Essai>{`classe SoldeInsuffisant(Erreur):
    fonction __créer__(soi, manque):
        parent().__créer__(f"il manque {manque} F")
        soi.manque = manque

fonction retirer(solde, montant):
    si montant > solde:
        échouer(SoldeInsuffisant(montant - solde))
    retourner solde - montant

essayer:
    retirer(500, 800)
sauf SoldeInsuffisant comme e:
    afficher("Refusé :", e)
    afficher("À déposer :", e.manque)`}</Essai>
      <p>
        Pour réunir les erreurs d'un projet, créez une classe de départ, puis faites-en hériter les autres :{" "}
        <code>sauf ErreurBoutique</code> les prend alors toutes.
      </p>

      <h2>Laisser passer une erreur</h2>
      <p>
        Dans un bloc <code>sauf</code>, <code>échouer()</code> sans argument relance l'erreur reçue. On peut ainsi noter
        un problème sans le cacher.
      </p>
      <Essai>{`essayer:
    [1, 2, 3][7]
sauf ErreurAccès:
    afficher("noté dans le journal")
    échouer()`}</Essai>

      <h2>Les erreurs d'une bibliothèque</h2>
      <p>
        Une erreur venue d'une bibliothèque Python se rattrape avec les mêmes classes, ou avec la classe de la
        bibliothèque. Voir <Link href="/docs/python-echanges">Échanges et limites</Link>. Pour comprendre un message,
        voir <Link href="/docs/erreurs">Lire une erreur</Link>.
      </p>

      <h2>Un exemple réaliste : importer des lignes douteuses</h2>
      <p>
        Une ligne illisible n'empêche pas de traiter les autres. Les refus sont gardés avec leur numéro, pour les corriger.
      </p>
      <Essai>{`lignes = ["Awa;16", "Boris;neuf", "Chantal", "David;11"]
notes = {}
refus = []

pour numéro, ligne dans énumérer(lignes, 1):
    essayer:
        nom, note = ligne.séparer(";")
        notes[nom] = entier(note)
    sauf ErreurValeur comme e:
        refus.ajouter((numéro, texte(e)))

afficher(notes)
pour numéro, raison dans refus:
    afficher(f"ligne {numéro} : {raison}")`}</Essai>

      <Fautes
        liste={[
          {
            titre: "Coller l'erreur à un texte",
            code: `essayer:
    entier("douze")
sauf ErreurValeur comme e:
    afficher("Refusé : " + e)`,
            message: `Erreur de type : « + » ne s'applique pas entre un texte et un objet ErreurValeur
  --> programme.fe, ligne 4, colonne 26
  |
4 |     afficher("Refusé : " + e)
  |                          ^
  = aide : convertissez avec texte(...), ou séparez-les : afficher(a, b)`,
            texte: "`e` est un objet, pas un texte. Écrivez `afficher(\"Refusé :\", e)`, `f\"Refusé : {e}\"` ou `\"Refusé : \" + e.message`.",
          },
{
            titre: "Écrire essayer sans sauf",
            code: `essayer:
    afficher(1 / 0)
afficher("suite")`,
            message: `Erreur de syntaxe : « sauf » attendu après le bloc « essayer »
  --> programme.fe, ligne 3, colonne 1
  |
3 | afficher("suite")
  | ^^^^^^^^
  = aide : écrivez sauf: puis ce qu'il faut faire en cas d'erreur`,
            texte: "Un bloc `essayer` est suivi d'au moins un `sauf` ou d'un `finalement`.",
          },
          {
            titre: "Attendre le mauvais genre",
            code: `essayer:
    afficher([1, 2][5])
sauf ErreurValeur:
    afficher("rattrapé")`,
            message: `Erreur d'accès : aucun élément au rang 5
  --> programme.fe, ligne 2, colonne 20
  |
2 |     afficher([1, 2][5])
  |                    ^
  = aide : les rangs vont de 0 à 1`,
            texte: "Une position absente est une `ErreurAccès`. Le premier mot du message indique le genre à rattraper.",
          },
        ]}
      />
    </>
  );
}
