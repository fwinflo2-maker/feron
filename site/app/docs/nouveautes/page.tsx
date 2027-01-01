import type { Metadata } from "next";
import Link from "next/link";
import { VERSION, VERSION_MAC_APPLE, VERSION_MAC_INTEL } from "@/lib/site";

export const metadata: Metadata = {
  title: "Notes de version",
  description: "Ce que contient chaque version de Feron.",
};

export default function Nouveautes() {
  return (
    <>
      <h1>Notes de version</h1>
      <p className="chapo">Ce que chaque version apporte au langage.</p>

      <h2>Feron 0.16.2, janvier 2027</h2>
      <ul>
        <li>
          Les attributs et les méthodes des objets se retrouvent avec moins de travail. Le langage ne change pas.
        </li>
      </ul>

      <h2>Feron 0.16.1, janvier 2027</h2>
      <ul>
        <li>
          Le moteur est plus rapide : appels de fonctions et de méthodes, boucles, tableaux. Le langage ne change pas.
        </li>
        <li>
          Les <Link href="/docs/mesures">mesures</Link> disent aussi ce que Python fait encore mieux.
        </li>
      </ul>

      <h2>Feron 0.16.0, janvier 2027</h2>
      <ul>
        <li>
          <code>feron depuis-python programme.py</code> traduit un programme Python en Feron. Ce qui n'a pas
          d'équivalent est nommé, jamais deviné. À essayer dans{" "}
          <Link href="/docs/depuis-python">Venir de Python</Link>, sans rien installer. Expérimental.
        </li>
        <li>
          <code>feron agent</code> prête les outils de Feron à un assistant de programmation : vérifier, exécuter à part,
          demander d'où vient une valeur. Expérimental.
        </li>
        <li>
          Dans le navigateur, une longue chaîne de formules <code>toujours</code> reçoit un message clair.
        </li>
      </ul>
      <p>
        La <Link href="/docs/version-0-16">version 0.16 en détail</Link> montre comment s'en servir.
      </p>

      <h2>Feron 0.15.1, janvier 2027</h2>
      <p>
        <Link href="/docs/ide">Feron IDE</Link> est en français dès sa première ouverture, et ses menus, réglages et messages qui
        restaient en anglais sont traduits.
      </p>

      <h2>Feron 0.15.0, décembre 2026</h2>
      <p>
        <code>pourquoi</code>, <code>toujours</code> et <code>tout ou rien</code> passent du calcul au métier.
      </p>
      <ul>
        <li>
          <code>parce que</code> justifie une valeur : motif, règle, auteur, date. <code>pourquoi net en clair</code> le redit à la
          personne concernée, <code>en données</code> à un autre programme. Expérimental.
        </li>
        <li>
          <code>toujours</code> ne refait que les formules dont une donnée a changé, et montre le cycle d'une formule qui dépend
          d'elle-même.
        </li>
        <li>
          <code>tout ou rien</code> annule aussi dans SQLite, PostgreSQL, MariaDB et MySQL, avec la bibliothèque <code>base</code> 0.2.
        </li>
        <li>
          La bibliothèque <code>envois</code> : un paiement ou un message part une fois les données validées.
        </li>
        <li>
          Les modules transactions et explications : attendre la validation, compenser, comparer deux résultats.
        </li>
      </ul>
      <p>
        La <Link href="/docs/version-0-15">version 0.15 en détail</Link> montre comment s'en servir.
      </p>

      <h2>Feron 0.14.0, décembre 2026</h2>
      <p>Atlas, un éditeur sur trois systèmes, six langages de plus, et une syntaxe gelée.</p>
      <ul>
        <li>
          <Link href="/docs/atlas">Atlas</Link>, le cadre web de Feron : pages par fichiers, composants vivants, scènes en 3D, moteur en
          Rust.
        </li>
        <li>
          <Link href="/docs/ide">Feron IDE</Link> sur la base ouverte de VS Code, sous Windows, macOS et Linux. L'édition légère garde le
          mode dessin.
        </li>
        <li>
          <Link href="/docs/autres-langages">Les bibliothèques</Link> de JavaScript, Java, PHP, Ruby, C# et C.
        </li>
        <li>
          <code>énumération</code>, <code>selon</code>, <code>à défaut</code>, et l'étoile pour ranger ou recopier une collection.
          Expérimental.
        </li>
        <li>
          <code>feron verifier --types</code> contrôle les éléments des listes et des dictionnaires.
        </li>
        <li>
          Une valeur de départ comme <code>l=[]</code> est refaite à chaque appel : relisez les fonctions qui comptaient sur son partage.
        </li>
        <li>
          Module <Link href="/docs/reseau">réseau</Link> : un corps de réponse doit avancer, dans 10 fois le <code>délai</code> plus une
          seconde par Kio reçu. Un service qui a 64 demandes en attente répond <code>503</code> aux suivantes.
        </li>
        <li>
          <code>feron paquet</code> refuse les noms réservés par Windows. <code>feron verifier</code> et les éditeurs ne lancent plus le
          Python d'un projet reçu d'ailleurs.
        </li>
      </ul>
      <p>
        La <Link href="/docs/version-0-14">version 0.14 en détail</Link> montre comment s'en servir.
      </p>

      <h2>Feron 0.13.0, décembre 2026</h2>
      <p>Dans Feron IDE, posez les éléments où vous voulez. Le langage n'a pas changé.</p>
      <ul>
        <li>
          <Link href="/docs/ide">Feron IDE</Link> : dans le dessin, un élément suit la souris et reste où vous le lâchez. Les autres
          ne bougent pas.
        </li>
        <li>Feron IDE : « Voir le code » montre à côté du dessin le programme qu'il écrit.</li>
        <li>Feron IDE : la page du dessin a la taille de la fenêtre du programme.</li>
      </ul>
      <p>
        La <Link href="/docs/version-0-13">version 0.13 en détail</Link> montre comment s'en servir.
      </p>

      <h2>Feron 0.12.0, décembre 2026</h2>
      <p>Feron IDE propose la suite de votre programme, et votre application reçoit son logo. Le langage n'a pas changé.</p>
      <ul>
        <li>
          <Link href="/docs/ide">Feron IDE</Link> : à chaque pause, un assistant propose la suite en gris. Tab l'accepte, Échap la
          refuse. Il demande l'extension Claude Code, un compte Anthropic et votre accord.
        </li>
        <li>
          Le logo de votre application se pose d'un clic dans le dessin, au coin gauche de la fenêtre. Le module{" "}
          <Link href="/docs/feron-ui">écran</Link> l'accepte aussi : <code>lancer(vue, logo="logo.png")</code>.
        </li>
        <li>Feron IDE : une extension livrée avec l'IDE se met à jour d'un clic.</li>
      </ul>
      <p>
        La <Link href="/docs/version-0-12">version 0.12 en détail</Link> montre comment l'activer et ce qui est envoyé.
      </p>

      <h2>Feron 0.11.0, décembre 2026</h2>
      <p>Des outils plus complets. Le langage n'a pas changé.</p>
      <ul>
        <li>Dans l'éditeur, un point après un objet propose les champs et les méthodes de sa classe.</li>
        <li>
          <code>feron paquet actualiser</code> prend la version suivante des <Link href="/docs/paquets">paquets</Link> du
          projet.
        </li>
        <li>
          Le service du module <Link href="/docs/reseau">réseau</Link> reçoit plusieurs clients à la fois.
        </li>
        <li>
          <Link href="/docs/ide">Feron IDE</Link> garde les blocs repliés d'une séance à l'autre.
        </li>
      </ul>
      <p>
        Le détail est dans la page <Link href="/docs/version-0-11">version 0.11</Link>.
      </p>
      {VERSION_MAC_INTEL !== VERSION && (
        <p className="note">Pour un Mac à processeur Intel, la version à télécharger est encore la {VERSION_MAC_INTEL} ; la {VERSION} suivra.</p>
      )}
      {VERSION_MAC_APPLE !== VERSION && (
        <p className="note">Pour un Mac à puce Apple, la version à télécharger est encore la {VERSION_MAC_APPLE} ; la {VERSION} suivra.</p>
      )}

      <h2>Feron 0.10.0, décembre 2026</h2>
      <p>Le dessin de Feron IDE est refait, et l'IDE s'ouvre sur vos projets.</p>
      <ul>
        <li>
          <Link href="/docs/ide">Feron IDE</Link> : un bouton, un champ ou une grille change de taille à la souris. Les éléments à
          poser sont à gauche, la page au milieu, les réglages à droite.
        </li>
        <li>Feron IDE : sans projet à rouvrir, l'accueil propose d'ouvrir un dossier ou de reprendre un projet récent.</li>
        <li>
          Une <code>fiche</code>, ou un objet dont la classe définit <code>__égal__</code>, ne sert plus de clé de dictionnaire.
          Une <code>Date</code> et un <code>Montant</code> non plus.
        </li>
        <li>
          <code>renvoyer</code>, <code>rattraper</code> et <code>enfin</code> sont stables.
        </li>
        <li>Avec le module écran, un élément de grille garde la largeur ou la hauteur qu'on lui donne.</li>
      </ul>
      <p>
        La <Link href="/docs/version-0-10">version 0.10 en détail</Link> dit quoi corriger dans un ancien programme.
      </p>

      <h2>Feron 0.9.0, décembre 2026</h2>
      <p>Des outils qui comprennent mieux un projet. Le langage n'a pas changé.</p>
      <ul>
        <li>Renommer une méthode, un attribut ou un champ de fiche le change dans tout le projet, héritage et listes d'objets compris.</li>
        <li>
          <Link href="/docs/ide">Feron IDE</Link> : un bloc se replie, les fichiers changés sont marqués, et une branche Git se change
          ou se crée d'un clic.
        </li>
      </ul>
      <p>
        La <Link href="/docs/version-0-9">version 0.9 en détail</Link> donne un exemple et les limites.
      </p>

      <h2>Feron 0.8.0, décembre 2026</h2>
      <p>Un Feron IDE plus complet, avec son propre installateur, et un catalogue de paquets.</p>
      <ul>
        <li>
          <Link href="/docs/ide">Feron IDE</Link> : terminal, versions du projet avec Git, relecture de ce qu'un assistant a changé,
          plusieurs curseurs et menus. Il se <Link href="/telecharger#feron-ide">télécharge à part</Link>.
        </li>
        <li>
          Un <Link href="/docs/paquets">catalogue</Link> : <code>feron paquet ajouter validation</code> prend un paquet par son nom.
        </li>
        <li>Renommer un nom, dans l'éditeur, le change dans tous les fichiers du projet.</li>
        <li>
          <code>modifie total</code> : une fonction change une variable du programme. Expérimental.
        </li>
        <li>
          Le débogueur change une variable pendant un arrêt, et le module <code>cobol</code> lit <code>REDEFINES</code>.
        </li>
      </ul>
      <p>
        La <Link href="/docs/version-0-8">version 0.8 en détail</Link> donne les exemples et les limites.
      </p>

      <h2>Feron 0.7.0, décembre 2026</h2>
      <p>Des explications plus complètes, de grands entiers sans Python, et des commandes pour gérer les bibliothèques.</p>
      <ul>
        <li>
          <Link href="/docs/pourquoi">pourquoi</Link> montre les 10 dernières parts d'une somme, répond sur l'expression écrite
          et ne change plus rien en mémoire. <code>pourquoi net comme raison</code> range la réponse.
        </li>
        <li>
          <code>tout ou rien</code> remet aussi ce qu'une fonction Python a changé dans une valeur de Feron.
        </li>
        <li>
          <code>feron verifier</code> donne des avertissements, par exemple pour une formule <code>toujours</code> qui modifie
          quelque chose.
        </li>
        <li>
          Un entier peut dépasser 64 bits, avec ou sans Python, jusqu'à environ 301 000 chiffres.
        </li>
        <li>
          <code>diviser</code> s'emploie sans import.
        </li>
        <li>
          De nouvelles commandes pour les <Link href="/docs/bibliotheques-approuvees">bibliothèques</Link> : <code>feron désinstaller</code>, <code>feron lister</code>,{" "}
          <code>feron actualiser</code> et <code>feron pip</code>. <code>feron aide</code> explique une commande ou un mot.
        </li>
        <li>Des corrections, et quelques programmes à modifier.</li>
      </ul>
      <p>
        La <Link href="/docs/version-0-7">version 0.7 en détail</Link> donne les exemples, les limites et les programmes à corriger.
      </p>

      <h2>Feron 0.6.0, décembre 2026</h2>
      <p>Une fenêtre pour écrire et dessiner des programmes, et moins de recours à Python.</p>
      <ul>
        <li>
          <Link href="/docs/ide">Feron IDE</Link>, sous Windows : écrire, exécuter, déboguer, et dessiner une interface en
          glissant ses éléments. Un clic sur un bouton du dessin propose ce qu'il peut faire aux autres, et le code s'écrit.
          Des extensions s'y installent, dont une pour parler avec Claude Code à côté du programme.
        </li>
        <li>
          Le module <code>réseau</code> : demandes et téléchargements en HTTP et HTTPS, petit serveur.
        </li>
        <li>
          Le module <code>parallèle</code> : un calcul réparti sur plusieurs cœurs.
        </li>
        <li>
          Le module <code>cobol</code> : les fichiers d'un programme COBOL, lus à partir de leur description.
        </li>
        <li>
          Les fuseaux horaires dans <code>dates</code>, et les fichiers en octets dans <code>fichiers</code>.
        </li>
        <li>
          Un moteur plus rapide : sur l'ordinateur des mesures, 2,7 fois pour les boucles et 1,6 fois pour les appels de
          fonction.
        </li>
      </ul>
      <p className="note">
        L'IDE et les trois modules sont expérimentaux. Aucun fichier venu d'un vrai ordinateur IBM n'a encore été essayé. La
        conversation de l'IDE n'a pas encore été essayée avec le vrai Claude Code, seulement avec un programme de remplacement.
      </p>
      <p>
        La <Link href="/docs/version-0-6">version 0.6 en détail</Link> montre les nouveautés avec des programmes.
      </p>

      <h2>Feron 0.5.0, décembre 2026</h2>
      <p>
        Des mots plus français, de vrais objets et des outils de développement. La{" "}
        <Link href="/docs/version-0-5">version 0.5 en détail</Link> montre chaque nouveauté avec un programme.
      </p>
      <h3>Langage</h3>
      <ul>
        <li>
          Un vocabulaire revu : <code>renvoyer</code>, <code>rattraper</code>, <code>x est un Livre</code>. Les anciens mots
          marchent toujours.
        </li>
        <li>
          Attributs déclarés, visibilité vérifiée, interfaces, et <code>fiche</code> pour décrire des données.
        </li>
        <li>
          Des nombres <code>exact</code>, et le module <code>métier</code> pour l'argent et les traitements par lots.
        </li>
        <li>
          Les modules <code>chemins</code>, <code>ensembles</code>, <code>motifs</code>, <code>programme</code> et{" "}
          <code>textes</code>, et l'heure dans <code>dates</code>.
        </li>
        <li>Les objets qui se désignent entre eux sont libérés pendant l'exécution.</li>
      </ul>
      <h3>Outils</h3>
      <ul>
        <li>
          <code>feron formater</code>, <code>feron tester</code>, <code>feron profiler</code> et{" "}
          <code>feron diagnostic</code>.
        </li>
        <li>
          Un serveur de langage et un débogueur, pour les éditeurs.
        </li>
        <li>Feron UI, un prototype de moteur d'interfaces, sous Windows.</li>
      </ul>
      <h3>À savoir</h3>
      <p>
        Un programme qui crée énormément d'objets peut demander 20 à 30 % de temps en plus : c'est le prix de la mémoire
        libérée.
      </p>

      <h2>Feron 0.4.0, décembre 2026</h2>
      <p>Feron explique ses résultats, et apporte ses propres modules et paquets.</p>
<h3>Langage</h3>
      <ul>
        <li>
          <Link href="/docs/pourquoi">Trois instructions</Link> : <code>pourquoi</code> explique une valeur,{" "}
          <code>toujours</code> garde une formule à jour, <code>tout ou rien</code> annule une opération ratée.
        </li>
        <li>
          <Link href="/docs/bibliotheque">Cinq modules fournis</Link>, sans Python : <code>fichiers</code>,{" "}
          <code>données</code>, <code>dates</code>, <code>hasard</code> et <code>maths</code>.
        </li>
      </ul>
      <h3>Outils</h3>
      <ul>
        <li>
          <Link href="/docs/paquets">Des paquets écrits en Feron</Link>, partagés par un dossier ou un dépôt Git, avec{" "}
          <code>feron paquet</code>.
        </li>
        <li>
          <Link href="/docs/commandes">feron verifier</Link> cherche les erreurs d'un projet sans l'exécuter.
        </li>
      </ul>

      <h2>Feron 0.3.0, décembre 2026</h2>
      <p>Les classes, les modules et les bibliothèques Python.</p>
      <h3>Langage</h3>
      <ul>
        <li>
          <Link href="/docs/classes">Classes</Link>, héritage, propriétés et méthodes spéciales.
        </li>
        <li>
          <Link href="/docs/modules">Modules et paquets</Link>, avec <code>importer</code> et <code>depuis</code>.
        </li>
        <li>
          <Link href="/docs/parametres">Paramètres</Link> par défaut, arguments nommés, <code>*args</code> et{" "}
          <code>**options</code>.
        </li>
        <li>
          <Link href="/docs/comprehensions">Compréhensions</Link> de listes et de dictionnaires, tranches avec un pas,
          remplacement d'un morceau de liste.
        </li>
        <li>
          <Link href="/docs/textes">Textes formatés</Link>, textes bruts et textes sur plusieurs lignes.
        </li>
        <li>
          Plusieurs <code>sauf</code>, choix du genre, <code>finalement</code> et{" "}
          <Link href="/docs/exceptions">erreurs personnelles</Link>.
        </li>
        <li>
          Le bloc <Link href="/docs/avec">avec</Link>, les <Link href="/docs/decorateurs">décorateurs</Link>,{" "}
          <code>supprimer</code>, les raccourcis comme <code>+=</code>, les opérations sur les bits.
        </li>
        <li>
          Nouvelles <Link href="/docs/fonctions-fournies">fonctions fournies</Link> : <code>trier</code>,{" "}
          <code>énumérer</code>, <code>associer</code>, <code>dictionnaire</code>, <code>est_un</code>,{" "}
          <code>quitter</code>.
        </li>
      </ul>
      <h3>Python</h3>
      <ul>
        <li>
          Import des <Link href="/docs/python">bibliothèques Python</Link> installées, avec partage des listes et des
          tableaux.
        </li>
        <li>
          Traduction des <Link href="/docs/python-echanges">erreurs Python</Link>, que <code>sauf</code> rattrape.
        </li>
        <li>
          <Link href="/docs/fichiers">Fichiers</Link> avec <code>ouvrir</code>, et{" "}
          <Link href="/docs/asynchrone">fonctions asynchrones</Link>.
        </li>
      </ul>
      <h3>Outils</h3>
      <ul>
        <li>
          <code>feron nouveau</code>, <code>feron installer</code> et <code>feron python</code>, pour{" "}
          <Link href="/docs/projets">créer un projet</Link>.
        </li>
      </ul>
      <h3>À vérifier dans vos programmes</h3>
      <p>
        Dans <code>sauf ... comme e</code>, <code>e</code> était un texte dans la version 0.2.0. C'est maintenant un objet
        erreur. <code>afficher("Refusé :", e)</code> donne le même résultat, mais <code>"Refusé : " + e</code> échoue :
        écrivez <code>texte(e)</code>, <code>e.message</code> ou un texte formaté.
      </p>
      <p>
        Si un programme nommait déjà une variable <code>trier</code> ou <code>associer</code>, il fonctionne toujours, mais
        n'a pas accès à la nouvelle fonction du même nom.
      </p>

      <h2>Feron 0.2.0, décembre 2026</h2>
      <p>Un programme complet s'exécute.</p>
      <h3>Langage</h3>
      <ul>
        <li>
          <Link href="/docs/instructions">Variables, conditions et boucles</Link>, avec <code>arrêter</code> et{" "}
          <code>continuer</code>.
        </li>
        <li>
          <Link href="/docs/fonctions">Fonctions</Link> récursives, imbriquées ou données en paramètre.
        </li>
        <li>
          <Link href="/docs/collections">Listes, tuples et dictionnaires</Link>, positions, tranches et appartenance avec{" "}
          <code>dans</code>.
        </li>
        <li>
          <code>essayer</code>, <code>sauf</code> et <code>échouer</code> pour signaler et rattraper une erreur.
        </li>
        <li>
          Les <Link href="/docs/fonctions-fournies">fonctions fournies</Link>, de <code>longueur</code> à{" "}
          <code>somme</code>.
        </li>
      </ul>
      <h3>Outils</h3>
      <ul>
        <li>La console interactive garde les variables et accepte les blocs, terminés par une ligne vide.</li>
        <li>Une erreur dans une fonction montre aussi la ligne de l'appel.</li>
        <li>Une faute de frappe dans un nom donne une suggestion.</li>
        <li>Dans le navigateur, un programme sans fin s'arrête sans bloquer la page.</li>
      </ul>

      <h2>Feron 0.1.0, décembre 2026</h2>
      <p>Première version : l'interpréteur évalue des expressions.</p>
      <h3>Langage</h3>
      <ul>
        <li>Entiers, décimaux, textes, booléens et rien.</li>
        <li>
          Calcul, comparaisons enchaînées, <code>et</code>, <code>ou</code>, <code>non</code>, parenthèses sur plusieurs
          lignes.
        </li>
        <li>La fonction <code>afficher</code> et les commentaires.</li>
        <li>Tous les mots-clés sont reconnus ; ceux des phases suivantes annoncent leur arrivée.</li>
      </ul>
      <h3>Outils</h3>
      <ul>
        <li>Exécution de fichiers, console interactive, affichage des jetons et de l'arbre.</li>
        <li>Erreurs en français, avec ligne, colonne, extrait et aide.</li>
        <li>
          L'interpréteur dans le navigateur, avec la <Link href="/console">console</Link> et la{" "}
          <Link href="/visite">visite guidée</Link>.
        </li>
        <li>
          L'<Link href="/atelier">atelier</Link>, qui anime le calcul d'une expression étape par étape.
        </li>
      </ul>

      <p>
        La suite est dans la <Link href="/docs/feuille-de-route">feuille de route</Link>.
      </p>
    </>
  );
}
