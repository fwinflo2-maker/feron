import type { Metadata } from "next";
import Link from "next/link";
import { Essai } from "@/components/Console";
import { ExemplePython } from "../_python";
import { Fautes } from "../_fautes";

export const metadata: Metadata = {
  title: "Décorateurs",
  description: "Modifier ou enregistrer une fonction ou une classe avec un décorateur @ en Feron.",
};

export default function Decorateurs() {
  return (
    <>
      <h1>Décorateurs</h1>
      <p className="chapo">
        Un décorateur reçoit une fonction ou une classe et donne ce qui la remplace. Il s'écrit au-dessus de la
        définition, après une arobase.
      </p>

      <h2>À quoi ça sert</h2>
      <p>
        Un décorateur ajoute le même comportement à plusieurs fonctions sans toucher à leur code : compter les appels, vérifier un
        droit, garder un résultat en mémoire, associer une adresse web. Si une seule fonction est concernée, écrivez plutôt
        ces lignes dans la fonction.
      </p>

      <h2>Le principe</h2>
      <p>
        <code>@crier</code> placé au-dessus de <code>fonction saluer</code> équivaut à écrire{" "}
        <code>saluer = crier(saluer)</code> juste après la définition.
      </p>
      <Essai>{`fonction crier(f):
    fonction enveloppe(*args, **options):
        retourner f(*args, **options).majuscules() + " !"
    retourner enveloppe

@crier
fonction saluer(nom):
    retourner "bonjour " + nom

saluer("Awa")`}</Essai>
      <p>
        L'enveloppe accepte <code>*args</code> et <code>**options</code> pour transmettre tous les{" "}
        <Link href="/docs/parametres">arguments</Link>, quels qu'ils soient.
      </p>

      <h2>Un décorateur avec des réglages</h2>
      <p>
        Pour donner des réglages, écrivez une fonction qui retourne le décorateur. Il y a alors trois niveaux : les
        réglages, la fonction décorée, puis l'appel.
      </p>
      <Essai>{`fonction réessayer(fois):
    fonction décorateur(f):
        fonction enveloppe(*args):
            pour essai dans intervalle(1, fois + 1):
                essayer:
                    retourner f(*args)
                sauf ErreurValeur comme e:
                    afficher(f"essai {essai} : {e}")
            échouer("abandon après " + texte(fois) + " essais")
        retourner enveloppe
    retourner décorateur

réponses = ["?", "douze", "12"]

@réessayer(3)
fonction lire_âge():
    retourner entier(réponses.retirer(0))

lire_âge()`}</Essai>

      <h2>Enregistrer des fonctions</h2>
      <p>
        Un décorateur peut aussi noter la fonction quelque part et la rendre telle quelle. C'est ainsi que Flask associe
        une adresse à une fonction.
      </p>
      <Essai>{`commandes = {}

fonction commande(nom):
    fonction noter(f):
        commandes[nom] = f
        retourner f
    retourner noter

@commande("somme")
fonction additionner(a, b):
    retourner a + b

@commande("produit")
fonction multiplier(a, b):
    retourner a * b

pour nom, f dans commandes.éléments():
    afficher(nom, f(6, 7))`}</Essai>

      <h2>Plusieurs décorateurs</h2>
      <p>Ils s'appliquent de bas en haut : le plus proche de la fonction passe en premier.</p>
      <Essai>{`fonction gras(f):
    retourner fonction(): "<b>" + f() + "</b>"

fonction italique(f):
    retourner fonction(): "<i>" + f() + "</i>"

@gras
@italique
fonction titre():
    retourner "Feron"

titre()`}</Essai>

      <h2>Ceux qui sont fournis</h2>
      <p>
        Dans une classe, <code>@propriété</code>, <code>@statique</code> et <code>@de_classe</code> changent la façon
        d'appeler une méthode. Ils sont expliqués dans <Link href="/docs/classes">Classes et objets</Link>.
      </p>

      <h2>Ceux des bibliothèques Python</h2>
      <p>
        Un décorateur Python s'emploie de la même façon. Celui-ci garde en mémoire les résultats déjà calculés. Il
        demande Python et ne s'exécute pas sur cette page.
      </p>
      <ExemplePython nom="memoire_python" />

      <h2>Un exemple réaliste : vérifier les arguments</h2>
      <p>
        Le contrôle est écrit une fois, puis appliqué à chaque calcul qui en a besoin.
      </p>
      <Essai>{`fonction positifs(f):
    fonction enveloppe(*nombres):
        pour n dans nombres:
            si n < 0:
                échouer(ErreurValeur(f"nombre positif attendu, {n} reçu"))
        retourner f(*nombres)
    retourner enveloppe

@positifs
fonction aire(largeur, hauteur):
    retourner largeur * hauteur

@positifs
fonction vitesse(distance, durée):
    retourner distance / durée

afficher(aire(3, 4), vitesse(120, 2))
essayer:
    aire(3, -4)
sauf ErreurValeur comme e:
    afficher("Refusé :", e)`}</Essai>

      <Fautes
        liste={[
          {
            titre: "Oublier de retourner l'enveloppe",
            code: `fonction noter(f):
    fonction enveloppe(*args):
        afficher("appel")
        retourner f(*args)

@noter
fonction double(n):
    retourner n * 2

double(4)`,
            message: `Erreur de type : rien ne s'appelle pas comme une fonction
   --> programme.feron, ligne 10, colonne 1
   |
10 | double(4)
   | ^^^^^^`,
            texte: "Le décorateur doit donner une fonction. Sans `retourner enveloppe`, `double` vaut `rien`.",
          },
        ]}
      />
    </>
  );
}
