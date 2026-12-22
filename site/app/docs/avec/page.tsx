import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";
import { ExemplePython } from "../_python";
import { Fautes } from "../_fautes";

export const metadata: Metadata = {
  title: "Le bloc avec",
  description: "Ouvrir une ressource et la refermer à coup sûr en Feron avec le bloc avec ... comme.",
};

export default function Avec() {
  return (
    <>
      <h1>Le bloc avec</h1>
      <p className="chapo">
        <code>avec</code> ouvre une ressource, exécute un bloc, puis la referme, même si une erreur survient.
      </p>

      <h2>À quoi ça sert</h2>
      <p>
        Un fichier, une connexion ou un verrou doivent être rendus après usage. Oublier de les fermer bloque d'autres programmes ou
        perd des données. <code>avec</code> s'en charge, y compris quand une erreur interrompt le bloc.
      </p>

      <h2>L'usage courant</h2>
      <p>
        Le cas le plus fréquent est un fichier. Il est fermé dès la fin du bloc, sans qu'on ait à y penser.{" "}
        <code>ouvrir</code> demande Python ; la page <Link href="/docs/fichiers">Lire et écrire des fichiers</Link> le
        détaille.
      </p>
      <ExemplePython nom="ecrire_puis_lire" />

      <h2>Écrire sa propre ressource</h2>
      <p>
        Tout objet qui a les méthodes <code>__entrer__</code> et <code>__sortir__</code> convient. Le résultat de{" "}
        <code>__entrer__</code> reçoit le nom placé après <code>comme</code>.
      </p>
      <Essai>{`classe Porte:
    fonction __créer__(soi, nom):
        soi.nom = nom

    fonction __entrer__(soi):
        afficher("ouvre", soi.nom)
        retourner soi

    fonction __sortir__(soi, genre, erreur, trace):
        afficher("ferme", soi.nom)

avec Porte("le garage") comme p:
    afficher("dans", p.nom)
afficher("dehors")`}</Essai>

      <h2>Quand une erreur survient</h2>
      <p>
        <code>__sortir__</code> est appelée quoi qu'il arrive. Sans erreur, ses trois paramètres valent{" "}
        <code>rien</code>. Avec une erreur, ils la décrivent. Si la méthode retourne <code>vrai</code>, l'erreur est
        considérée comme traitée ; sinon elle continue son chemin.
      </p>
      <Essai>{`classe Tolérer:
    fonction __entrer__(soi):
        retourner soi

    fonction __sortir__(soi, genre, erreur, trace):
        si genre == rien:
            retourner faux
        afficher("ignoré :", erreur)
        retourner vrai

avec Tolérer():
    afficher(1 / 0)
afficher("le programme continue")`}</Essai>

      <h2>Plusieurs ressources</h2>
      <p>Séparées par une virgule, elles s'ouvrent de gauche à droite et se referment dans l'ordre inverse.</p>
      <Essai>{`classe Porte:
    fonction __créer__(soi, nom):
        soi.nom = nom
    fonction __entrer__(soi):
        afficher("ouvre", soi.nom)
        retourner soi
    fonction __sortir__(soi, *détails):
        afficher("ferme", soi.nom)

avec Porte("la grille") comme g, Porte("la maison") comme m:
    afficher("à l'intérieur")`}</Essai>

      <h2>À savoir</h2>
      <ul>
        <li>
          Pour un simple bloc de nettoyage, sans objet à ouvrir, <code>finalement</code> suffit : voir{" "}
          <Link href="/docs/exceptions">Gérer les erreurs</Link>.
        </li>
        <li>
          Dans une fonction asynchrone, le même mot <code>avec</code> sert aussi aux ressources asynchrones de Python.
        </li>
        <li>
          <code>avec</code> n'est un mot du langage que dans cette construction. Une variable peut s'appeler{" "}
          <code>avec</code>.
        </li>
      </ul>

      <h2>Un exemple réaliste : tout ou rien</h2>
      <p>
        Si une étape échoue, le stock retrouve son état de départ.
      </p>
      <Essai>{`classe Transaction:
    fonction __créer__(soi, stock):
        soi.stock = stock

    fonction __entrer__(soi):
        soi.copie = soi.stock.copier()
        retourner soi.stock

    fonction __sortir__(soi, genre, erreur, trace):
        si genre != rien:
            pour nom, n dans soi.copie.éléments():
                soi.stock[nom] = n
            afficher("annulé :", erreur)
        retourner vrai

stock = {"pain": 5, "lait": 2}
avec Transaction(stock) comme s:
    s["pain"] -= 3
    s["riz"] -= 1
afficher(stock)`}</Essai>

      <Fautes
        liste={[
          {
            titre: "Employer un objet qui ne convient pas",
            code: `nombres = [1, 2, 3]
avec nombres comme n:
    afficher(n)`,
            message: `Erreur de type : « avec » ne s'emploie pas avec une liste
  --> programme.feron, ligne 2, colonne 6
  |
2 | avec nombres comme n:
  |      ^^^^^^^
  = aide : il attend un objet qui a les méthodes __entrer__ et __sortir__`,
            texte: "L'objet doit avoir les méthodes `__entrer__` et `__sortir__`.",
          },
        ]}
      />
    </>
  );
}
