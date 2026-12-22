import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";

export const metadata: Metadata = {
  title: "Fonctions",
  description: "Créer des fonctions en Feron : paramètres, retour, portée des variables, récursivité.",
};

export default function Fonctions() {
  return (
    <>
      <h1>Fonctions</h1>
      <p className="chapo">Donner un nom à un calcul, puis s'en servir autant de fois qu'il le faut.</p>

      <h2>Créer et appeler</h2>
      <p>
        Les paramètres reçoivent les valeurs dans l'ordre de l'appel. Leur nombre doit correspondre, sinon Feron
        signale une erreur.
      </p>
      <Essai>{`fonction aire(largeur, hauteur):
    retourner largeur * hauteur

afficher(aire(3, 4))
aire(3)`}</Essai>

      <h2>Retourner une réponse</h2>
      <p>
        <code>retourner</code> termine la fonction et donne sa valeur. Sans <code>retourner</code>, une fonction
        vaut <code>rien</code>. Pour répondre par plusieurs valeurs, séparez-les par des virgules.
      </p>
      <Essai>{`fonction extrêmes(valeurs):
    retourner minimum(valeurs), maximum(valeurs)

bas, haut = extrêmes([12, 4, 19])
afficher("de", bas, "à", haut)`}</Essai>

      <h2>Les variables d'une fonction</h2>
      <p>
        Une variable qui reçoit une valeur dans une fonction n'existe que dans cette fonction. Une fonction peut lire
        les variables du programme, mais pas les remplacer. Pour transmettre un résultat, retournez-le.
      </p>
      <Essai>{`taux = 0.2

fonction avec_taxe(prix):
    total = prix * (1 + taux)
    retourner total

afficher(avec_taxe(100))
total`}</Essai>
      <p>
        Une liste ou un dictionnaire reçu en paramètre est partagé avec l'appelant, comme en Python : le modifier dans
        la fonction le modifie partout. Utilisez <code>copier()</code> pour travailler à part.
      </p>

      <h2>S'appeler soi-même</h2>
      <p>
        Une fonction récursive se rappelle sur un problème plus petit, jusqu'à un cas simple. Sans cas simple, Feron
        arrête le programme avec une erreur.
      </p>
      <Essai>{`fonction chiffres(n):
    si n < 10:
        retourner 1
    retourner 1 + chiffres(n // 10)

afficher(chiffres(2026))

fonction sans_fin(n):
    retourner sans_fin(n + 1)
sans_fin(0)`}</Essai>

      <h2>Une fonction est une valeur</h2>
      <p>
        On peut la ranger dans une variable, la donner à une autre fonction ou la retourner. Une fonction créée dans
        une autre garde l'accès aux variables qui l'entourent.
      </p>
      <Essai>{`fonction multiplicateur(facteur):
    fonction multiplier(x):
        retourner x * facteur
    retourner multiplier

triple = multiplicateur(3)
afficher(triple(14))`}</Essai>
      <p>
        Feron fournit aussi ses propres fonctions, réunies dans la page{" "}
        <Link href="/docs/fonctions-fournies">Fonctions fournies</Link>.
      </p>
    </>
  );
}
