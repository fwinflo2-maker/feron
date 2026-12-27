# Feron pour VS Code

Page pour les développeurs. Celle de la place de marché est [README.md](README.md) ; la marche à
suivre pour publier est dans [Publier l'extension](../../docs/PUBLIER_EXTENSION.md). Publiée sur la place de marché.

- couleurs du langage, repli et indentation ;
- erreurs pendant la saisie : les mêmes que celles de `feron verifier --types` ;
- complétion des mots-clés, des fonctions fournies, des noms visibles à cet
  endroit, des membres d'un module et de ceux d'un objet dont la classe se
  déduit ; les accents sont facultatifs ;
- aide au survol, aller à la définition (aussi dans un autre fichier),
  recherche des emplois, plan du fichier ;
- renommage dans tous les fichiers du dossier, refusé si le sens du programme changerait ;
- mise en page (`feron formater`) ;
- commandes « Exécuter ce programme » et « Lancer les tests du projet » ;
- débogueur : F5 sur un programme ouvert, sans rien configurer. Points d'arrêt,
  avec ou sans condition, pas à pas, variables de chaque appel, expressions à
  surveiller, arrêt sur erreur. Dans la console de débogage, `pourquoi x` dit
  d'où vient la valeur de x ; quand le programme tourne, ce que vous y tapez
  répond à `demander`.

Les réponses viennent toutes de `feron serveur` et de `feron deboguer`, donc du lexer, du
parser et de la vérification du langage lui-même. Un autre éditeur qui parle le
Language Server Protocol, ou le Debug Adapter Protocol, peut lancer les mêmes
commandes.

## Installer

Il faut une version de Feron qui connaît `feron serveur` (0.5 pour les mots récents).

    node construire.mjs
    code --install-extension feron-0.5.0.vsix

Si `feron` n'est pas dans le PATH, donnez son chemin complet dans le réglage
« Feron : Commande ».

## Limites

- Pendant un arrêt, une variable se change depuis la liste des variables, pas en écrivant `n = 3` dans la console.
- Le renommage refuse les noms de modules et tout emploi qu'il ne peut pas suivre. Il ne lit pas les fichiers Python.
- Les fichiers jamais enregistrés ont les couleurs, mais pas les erreurs.
- Dans un dossier non approuvé, la commande `feron` n'est pas lancée.

## Tester

    FERON=../../feron/target/debug/feron node --test essais.mjs

Dans un vrai VS Code, avec un profil temporaire qui ne touche pas au vôtre :

    FERON=../../feron/target/debug/feron node essais-reels.mjs
