import type { Metadata } from "next";
import Link from "next/link";
import { DEPOT } from "@/lib/site";

export const metadata: Metadata = {
  title: "Questions fréquentes",
  description: "Les vraies questions sur Feron : à quoi il sert, performances, limites, installation, licence.",
};

export default function Questions() {
  return (
    <>
      <h1>Questions fréquentes</h1>
      <p className="chapo">Les questions que l'on se pose avant de choisir un langage.</p>

      <h2>Pourquoi Feron</h2>
      <p>
        Les raisons du projet sont présentées dans <Link href="/pourquoi">Pourquoi Feron</Link>. Voici les réponses aux
        objections les plus courantes.
      </p>
      <h3>Pourquoi ne pas simplement utiliser Python ?</h3>
      <p>
        Parce que Feron fait en un mot ce qu'il faudrait écrire en Python : <Link href="/docs/pourquoi">justifier une valeur,
        tenir une formule à jour, annuler une opération</Link>. Il parle français jusque dans ses erreurs, et il importe les
        bibliothèques de Python quand vous en avez besoin. La page{" "}
        <Link href="/docs/comparaison">Feron et les autres langages</Link> montre le même programme dans les deux.
      </p>
      <h3>Les mots-clés anglais sont peu nombreux. Pourquoi les traduire ?</h3>
      <p>
        Leur nombre n'est pas toute la question. Un débutant rencontre en même temps la logique, la syntaxe, les messages
        d'erreur et la documentation. Dans Feron, tout est en français. Un élève y gagne le plus, mais aussi toute personne qui
        doit relire une règle sans être du métier.
      </p>
      <h3>Apprendre Feron, n'est-ce pas du temps perdu ?</h3>
      <p>
        Non. Variables, conditions, boucles, fonctions et classes existent dans la plupart des langages. Ce sont les idées qui
        demandent du temps, pas les mots. Pour passer à Python, par exemple, la table de traduction tient sur{" "}
        <Link href="/docs/depuis-python">une page</Link>.
      </p>
      <h3>Un programme en français ne coupe-t-il pas du reste du monde ?</h3>
      <p>
        Non : les idées et la structure sont celles des autres langages, et les bibliothèques de Python sont les mêmes. Pour une
        classe, une association ou une entreprise francophone, le programme devient lisible par tous. Dans une équipe où
        personne ne lit le français, l'anglais reste plus simple.
      </p>
      <h3>Que peut-on faire avec ?</h3>
      <p>
        Des calculs de paie, de facture ou de stock, des outils en ligne de commande, de petites applications graphiques. Avec
        une bibliothèque externe, de l'
        <Link href="/docs/guides/donnees">analyse de données</Link>, des{" "}
        <Link href="/docs/guides/graphiques">graphiques</Link>, des <Link href="/docs/guides/site-web">sites web</Link> ou
        de l'<Link href="/docs/guides/apprentissage-automatique">apprentissage automatique</Link>.
      </p>

      <h2>Limites</h2>
      <h3>Feron est-il prêt pour un vrai projet ?</h3>
      <p>
        Oui pour apprendre, enseigner et écrire ses propres outils : modules, classes, tests, débogueur et paquets sont là.
        Avant la version 1, le langage peut encore changer : n'en faites pas dépendre une activité critique. La{" "}
        <Link href="/docs/feuille-de-route">feuille de route</Link> dit ce qui reste à faire, et ce que la version 1{" "}
        <Link href="/docs/feuille-de-route#compatibilite">garantira</Link>.
      </p>
      <h3>Feron est-il plus rapide que Python ?</h3>
      <p>
        Cela dépend du programme. Dans nos <Link href="/docs/mesures">mesures</Link>, sur vingt-six programmes, Feron
        passe devant pour onze : démarrage, boucles, nombres premiers, calcul numérique, collections, mémoire, structures
        imbriquées, calcul exact, erreurs, allocations et formats. Python reste devant pour huit : Fibonacci, appels de
        fonction, objets, listes dynamiques, matrices, rapport de ventes et lecture d'un fichier de ventes. Les deux se valent
        pour sept. Le code et les chiffres sont publiés.
      </p>
      <h3>Et pour de gros calculs ?</h3>
      <p>
        Confiez-les à une bibliothèque comme NumPy : le calcul se fait alors dans son propre code, et la vitesse de Feron
        compte peu. Évitez en revanche une longue boucle qui appelle Python à chaque tour.
      </p>
      <h3>Qu'est-ce qui manque par rapport à Python ?</h3>
      <p>
        Surtout les générateurs. L'équivalent de <code>match</code>, <code>selon</code>, est écrit et arrive dans la
        prochaine version. La liste complète, avec une solution pour chaque cas, est dans <Link href="/docs/depuis-python">Venir de Python</Link>.
      </p>
      <h3>Y a-t-il une extension pour mon éditeur ?</h3>
      <p>
        Oui, pour VS Code : <a href="https://marketplace.visualstudio.com/items?itemName=nexus-technologiescorp.feron">l'extension Feron</a>,
        publiée en préversion. Elle demande Feron 0.8 et apporte les couleurs, les erreurs, la complétion et le
        débogueur. Sous Windows, <Link href="/docs/ide">Feron IDE</Link> est prêt à l'emploi. Tout autre éditeur de
        texte convient ; réglez-le pour indenter avec quatre espaces. La <Link href="/console">console</Link> du site, elle, colore le code.
      </p>
      <h3>Une intelligence artificielle ou un forum pourra-t-il m'aider ?</h3>
      <p>
        Oui, si vous lui montrez le langage : donnez à votre assistant la page{" "}
        <Link href="/docs/mots-cles">Mots-clés</Link>, puis essayez dans la console ce qu'il propose. Feron est récent, et un
        assistant le confond parfois avec Python.
      </p>

      <h2>Le langage</h2>
      <h3>Les accents sont-ils obligatoires ?</h3>
      <p>
        Oui, dans les mots du langage : <code>arrêter</code>, <code>décimal</code>, <code>énumérer</code>. Si vous en
        oubliez un, Feron propose le mot correct. Dans vos propres noms, vous choisissez, mais <code>prénom</code> et{" "}
        <code>prenom</code> sont deux variables différentes.
      </p>
      <h3>Et avec un clavier sans accents ?</h3>
      <p>
        C'est une vraie gêne. Un éditeur qui complète les mots, ou la disposition « international » de votre système, la
        réduit. Il n'existe pas d'écriture sans accents des mots du langage.
      </p>
      <h3>Pourquoi le point et pas la virgule pour les décimaux ?</h3>
      <p>
        La virgule sépare déjà les valeurs d'une liste ou les arguments d'une fonction : <code>f(2,5)</code> serait
        ambigu. Pour lire une saisie à la française, écrivez <code>décimal(saisie.remplacer(",", "."))</code>.
      </p>
      <h3>Pourquoi mélanger un texte et un nombre est-il refusé ?</h3>
      <p>
        Parce que <code>"12" + 3</code> peut vouloir dire 15 ou « 123 ». Feron préfère une erreur claire à un résultat que
        vous n'attendiez pas. Un <Link href="/docs/textes">texte formaté</Link> lève l'ambiguïté.
      </p>

      <h2>Python et Rust</h2>
      <h3>Feron est-il une traduction de Python ?</h3>
      <p>
        Non. Feron a son propre interpréteur, écrit en Rust, et exécute vos programmes lui-même. Python ne démarre que pour
        une bibliothèque externe, <code>ouvrir</code> et <code>attendre</code>. Les deux langages se ressemblent par la
        disposition en blocs indentés ; leurs règles diffèrent sur l'argent, les types et les erreurs. L'
        <Link href="/docs/architecture">architecture</Link> est décrite en détail.
      </p>
      <h3>Faut-il installer Python ?</h3>
      <p>
        Non, si vous avez téléchargé Feron : Python est compris. Si vous l'avez compilé, il faut Python 3.9 ou plus récent
        pour importer une bibliothèque, appeler <code>ouvrir</code> ou employer <code>attendre</code>. Le reste du langage s'en passe.
      </p>
      <h3>Comment installer une bibliothèque ?</h3>
      <p>
        Avec <code>feron installer</code> et son nom, puis <code>importer</code> dans le programme. C'est la même commande pour
        toutes. La page <Link href="/docs/bibliotheques-approuvees">Bibliothèques pour Feron</Link> les présente par
        usage, et <Link href="/docs/bibliotheques-fonctionnement">Comment ça marche</Link> explique le reste.
      </p>
      <h3>Que veut dire une bibliothèque « approuvée » ?</h3>
      <p>
        Que notre essai automatique l'a installée et employée avec succès sous Windows, Linux et macOS, avec un petit programme.
        Ce n'est pas une garantie de sécurité. Elle appartient à ses auteurs : Feron ne l'a pas écrite.
      </p>
      <h3>Toutes les bibliothèques fonctionnent-elles ?</h3>
      <p>
        Feron charge le vrai Python : une bibliothèque installée s'importe normalement, sans liste à respecter. Personne
        ne peut toutefois les avoir toutes essayées. Celles qui relisent le code source de vos fonctions, en particulier,
        s'attendent à y trouver du Python. Voir les <Link href="/docs/python-echanges">limites connues</Link>.
      </p>
      <h3>Puis-je utiliser mes fichiers .py ?</h3>
      <p>
        Oui, en les important : un fichier <code>outils.py</code> placé dans le dossier du projet s'importe avec{" "}
        <code>importer outils</code>. La commande <code>feron</code> n'exécute pas directement un fichier Python.
      </p>

      <h2>Le site et le code</h2>
      <h3>Mon code est-il envoyé quelque part ?</h3>
      <p>
        Non. L'interpréteur est téléchargé une fois, puis tout s'exécute dans votre navigateur. Un lien de partage
        contient le programme dans l'adresse elle-même, dans une partie que le navigateur n'envoie pas au serveur.
      </p>
      <h3>Pourquoi importer échoue-t-il dans la console du site ?</h3>
      <p>
        Le navigateur n'a ni Python ni vos fichiers. Les <Link href="/docs/bibliotheque">modules fournis avec Feron</Link>,
        comme <code>dates</code> ou <code>maths</code>, y fonctionnent ; les autres demandent un ordinateur.
      </p>
      <h3>Et si le projet s'arrêtait ?</h3>
      <p>
        Le code source est ouvert, sous licence MIT, dans le <a href={DEPOT}>dépôt GitHub</a>. Chacun peut le copier, le
        corriger et continuer. Une version déjà installée continue de fonctionner.
      </p>
      <h3>Comment signaler un problème ?</h3>
      <p>
        Ouvrez un ticket dans le <a href={`${DEPOT}/issues`}>suivi du dépôt</a>, avec le programme et le message
        obtenu.
      </p>
    </>
  );
}
