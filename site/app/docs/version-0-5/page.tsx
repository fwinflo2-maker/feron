import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "La version 0.5 en détail",
  description: "Un vocabulaire plus français, un modèle objet complet, des nombres exacts et un premier moteur d'interfaces : ce qu'apporte Feron 0.5.",
};

const MOTS = [
  ["`retourner x`", "`renvoyer x`", "Le verbe qu'on emploie pour une fonction"],
  ["`sauf ErreurValeur comme e:`", "`rattraper ErreurValeur comme e:`", "« Sauf » veut dire le contraire de ce qu'il fait"],
  ["`finalement:`", "`enfin:`", "Plus court, et sans idée d'hésitation"],
  ["`pour x dans l:`", "`pour chaque x dans l:`", "La phrase est complète ; « chaque » reste facultatif"],
  ["`non x dans l`", "`x pas dans l`", "Se lit dans l'ordre"],
  ["`est_un(x, Livre)`", "`x est un Livre`", "Et `x n'est pas un Livre`"],
];

function Capture({ nom, largeur, hauteur, alt, legende }: { nom: string; largeur: number; hauteur: number; alt: string; legende: string }) {
  return (
    <figure className="capture">
      <img src={`/ecran/${nom}.webp`} width={largeur} height={hauteur} alt={alt} loading="lazy" />
      <figcaption>{legende}</figcaption>
    </figure>
  );
}

export default function ProchaineVersion() {
  return (
    <>
      <h1>La version 0.5 en détail</h1>
      <p className="chapo">Des mots plus français, de vrais objets, des nombres exacts, et des fenêtres dessinées par Feron lui-même.</p>
      <p className="note">
        Le vocabulaire, les objets, les nombres exacts, le débogueur et Feron UI sont expérimentaux : ils peuvent encore
        changer. Les programmes livrés avec la 0.3.0 et la 0.4.0 marchent sans modification.
      </p>
      <p>
        Un programme se termine maintenant par <code>.fe</code>. Vos fichiers <code>.feron</code> marchent toujours.
      </p>

      <h2>Des mots qui se lisent en français</h2>
      <p>
        Chaque mot-clé a été rejugé : dit-il ce qu'il fait à quelqu'un qui n'a jamais programmé ? Six écritures changent. Les
        anciennes marchent toujours.
      </p>
      <Tableau titres={["Avant", "Depuis la 0.5", "Pourquoi"]} lignes={MOTS} />
      <Code>{`importer racine depuis maths

fonction côté(aire):
    essayer:
        si aire n'est pas un entier:
            échouer("il faut un entier")
        renvoyer racine(aire)
    rattraper comme e:
        renvoyer e

pour chaque aire dans [9, "neuf"]:
    afficher(côté(aire))`}</Code>
      <p>
        S'ajoutent <code>a est b</code>, pour savoir si deux noms désignent le même objet, et <code>constante</code>, pour un
        nom qui ne change plus. <code>feron moderniser</code> remplace les anciens mots d'un programme, et{" "}
        <code>feron vocabulaire</code> explique chacun d'eux.
      </p>

      <h2>De vrais objets</h2>
      <p>
        Une classe déclare ses données et dit qui peut y toucher. Le langage le vérifie : lire un attribut privé depuis
        l'extérieur est une erreur, pas une convention.
      </p>
      <Code>{`interface Empruntable:
    fonction peut_sortir(soi) -> booléen

classe abstraite Document respecte Empruntable:
    attribut constant titre: texte
    attribut protégé sorti = faux

    constructeur(soi, titre):
        soi.titre = titre

    fonction abstraite durée(soi) -> entier

    fonction peut_sortir(soi):
        renvoyer non soi.sorti

classe Livre hérite de Document:
    fonction durée(soi):
        renvoyer 21

livre = Livre("Une si longue lettre")
afficher(livre.titre, livre.durée(), livre est un Empruntable)`}</Code>
      <ul>
        <li>Attributs publics, protégés, internes ou privés ; constants ou partagés.</li>
        <li>Propriétés calculées, en lecture et en écriture.</li>
        <li>Classes abstraites ou finales, et interfaces vérifiées dès la définition.</li>
        <li>
          Le type d'un attribut déclaré est vérifié pendant l'exécution, et celui des fonctions avec{" "}
          <code>feron --types</code>.
        </li>
      </ul>
      <p>
        Tout marche sans Python. Deux objets qui se désignent l'un l'autre, comme un parent et son enfant, sont libérés dès que
        plus personne ne s'en sert. Jusqu'à la 0.4.0, ils attendaient la fin du programme.
      </p>
      <h3>Une fiche, pour décrire des données</h3>
      <p>
        Beaucoup de classes ne font que garder et vérifier des valeurs. Une <code>fiche</code> le dit sans répétition : les
        champs, les règles, les calculs. C'est un prototype, gardé ou retiré selon les essais.
      </p>
      <Code>{`fiche Ligne:
    produit: texte
    quantité: entier
    prix: exact
    exige quantité > 0, "la quantité est positive"
    toujours total = quantité * prix

riz = Ligne("riz", 2, exact("9.50"))
afficher(riz.total, riz.avec(quantité=3).total)`}</Code>

      <h2>Des nombres exacts pour l'argent</h2>
      <p>
        Dans presque tous les langages, 0.1 + 0.2 ne vaut pas 0.3. <code>exact</code> compte comme sur le papier. Un calcul
        donne le résultat juste ou une erreur, jamais un arrondi caché.
      </p>
      <Code>{`depuis métier importer répartir, diviser, Montant

afficher(exact("0.1") + exact("0.2") == exact("0.3"))
afficher(répartir(100, [1, 1, 1]))
afficher(diviser(10, 3, 2))
afficher(Montant("19.99", "EUR") * 3)`}</Code>
      <p>
        Le module <code>métier</code> lit aussi des enregistrements de largeur fixe, traite de grands fichiers par lots et
        reprend après un arrêt. Il ne lit pas encore les formats binaires de COBOL, et Feron n'est pas certifié pour la
        banque. <Link href="/docs/metier">Toute la page Feron Métier</Link>.
      </p>

      <h2>L'heure, les chemins, les accents</h2>
      <p>Quatre besoins courants ne demandent plus Python.</p>
      <Code>{`importer chemins, dates, ensembles, textes

départ = dates.lire_moment("2026-12-23 22:30")
afficher(départ.plus(heures=3).en_lettres())
afficher(chemins.joindre("photos", "2026", "mer.jpg"))
afficher(trier(["zèbre", "école", "facile"], clé=textes.clé_de_tri))
a = ensembles.en_ensemble([1, 2, 3])
afficher(2 dans a, longueur(a.union([3, 4])))`}</Code>
      <p>Un moment ne connaît pas son fuseau horaire : il manque encore de quoi convertir l'heure d'un pays à l'autre.</p>

      <h2>Un débogueur</h2>
      <p>
        <code>feron deboguer</code> arrête un programme où vous voulez, pour un éditeur qui parle le protocole DAP. On avance ligne par ligne, on lit les variables
        de chaque fonction, on calcule une expression. Pendant l'arrêt, <code>pourquoi x</code> raconte d'où vient la valeur de{" "}
        <code>x</code>.
      </p>
      <p>
        Il suit aussi les programmes en plusieurs fichiers. Il ne change pas les variables. Une extension VS Code
        l'emploie avec F5 ; elle n'a été essayée qu'avec un éditeur simulé et n'est pas encore publiée.
      </p>

      <h2>Feron UI, un premier moteur d'interfaces</h2>
      <p>
        <Link href="/docs/feron-ui">Toute la page Feron UI</Link>.
      </p>
      <p>
        Un module, <code>écran</code>, dessine des applications complètes. Le moteur est écrit pour Feron, sans Qt, sans
        navigateur et sans bibliothèque extérieure.
      </p>
      <Capture
        nom="gestion-clair"
        largeur={1120}
        hauteur={740}
        alt="Tableau de bord d'une application de gestion : trois indicateurs, les ventes de chaque mois en barres et les dernières commandes."
        legende="Une application de gestion écrite en Feron. Image produite par le moteur ; les données sont inventées."
      />
      <Code>{`importer Bouton, Colonne, Texte, Titre, lancer depuis écran

état = {"nombre": 0}
toujours message = f"{état['nombre']} passages"

fonction compter():
    état["nombre"] += 1

fonction vue():
    renvoyer Colonne(
        Titre("Accueil"),
        Texte(message),
        Bouton("Ajouter", compter, variante="principal"),
        espace=16, intérieur=24,
    )

lancer(vue, "Accueil", 480, 320)`}</Code>
      <p>
        Une fonction décrit l'écran, <code>toujours</code> garde les valeurs à jour, et le moteur ne repeint que ce qui a
        changé.
      </p>
      <Capture
        nom="galerie"
        largeur={1060}
        hauteur={720}
        alt="Galerie des composants : boutons, curseur, barre de progression, champs, cases à cocher et dialogue."
        legende="La galerie des composants."
      />
      <Capture
        nom="gestion-sombre"
        largeur={1120}
        hauteur={740}
        alt="La même application de gestion, dans le thème sombre."
        legende="Le même programme en thème sombre, un des quatre thèmes."
      />
      <h3>Dessiner sans écrire</h3>
      <p>
        <code>feron concevoir vue.fe</code> ouvre un concepteur : on pose les éléments, on les déplace à la souris, et il
        écrit un programme Feron lisible. C'est un prototype. <code>feron suivre</code> applique vos modifications à une
        application ouverte sans perdre ce qu'elle contient.{" "}
        <Link href="/docs/concepteur">Toute la page du concepteur</Link>.
      </p>
      <Capture
        nom="concepteur"
        largeur={1180}
        hauteur={760}
        alt="Le concepteur : la liste des éléments à gauche, la page dessinée au centre, les réglages de l'élément choisi à droite."
        legende="Le concepteur, lui-même écrit en Feron."
      />
      <h3>Ce qu'il ne sait pas faire</h3>
      <ul>
        <li>Ouvrir une fenêtre ailleurs que sous Windows : c'est le seul système essayé.</li>
        <li>
          Garantir l'accès aux personnes aveugles. Tout s'emploie au clavier et le moteur décrit chaque élément à Windows,
          mais aucun lecteur d'écran réel n'a été essayé : ne l'employez pas encore pour un service public.
        </li>
        <li>Écrire de droite à gauche, réagir au toucher, montrer des images ou des menus.</li>
        <li>
          Rester fluide avec des milliers d'éléments visibles à la fois. Une longue liste ne pose pas de problème : seules
          ses lignes visibles sont décrites.
        </li>
      </ul>

      <h2>Et ensuite</h2>
      <p>
        <Link href="/docs/demarrer">Installez Feron</Link> pour l'essayer. Ce qui vient après est dans la{" "}
        <Link href="/docs/feuille-de-route">feuille de route</Link>.
      </p>
    </>
  );
}
