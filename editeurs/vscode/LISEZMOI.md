# Feron pour VS Code

Extension en développement, non publiée sur la place de marché.

- couleurs du langage, repli et indentation ;
- erreurs pendant la saisie : les mêmes que celles de `feron verifier --types` ;
- complétion des mots-clés, des fonctions fournies, des noms visibles à cet
  endroit et des membres d'un module ;
- aide au survol, aller à la définition (aussi dans un autre fichier),
  recherche des emplois, plan du fichier ;
- renommage dans un fichier, refusé si le sens du programme changerait ;
- mise en page (`feron formater`) ;
- commandes « Exécuter ce programme » et « Lancer les tests du projet ».

Les réponses viennent toutes de `feron serveur`, c'est-à-dire du lexer, du
parser et de la vérification du langage lui-même. Un autre éditeur qui parle le
Language Server Protocol peut lancer la même commande.

## Installer

Il faut une version de Feron qui connaît `feron serveur` (0.5 pour les mots récents).

    node construire.mjs
    code --install-extension feron-0.2.0.vsix

Si `feron` n'est pas dans le PATH, donnez son chemin complet dans le réglage
« Feron : Commande ».

## Limites

- Pas de débogueur.
- Le renommage ne touche qu'un fichier. Il refuse les membres de classe, les
  noms importés et ceux qu'un autre fichier du dossier emploie.
- Les fichiers jamais enregistrés ont les couleurs, mais pas les erreurs.
- Dans un dossier non approuvé, la commande `feron` n'est pas lancée.

## Tester

    FERON=../../feron/target/debug/feron node --test essais.mjs
