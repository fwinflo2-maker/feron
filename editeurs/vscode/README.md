# Feron pour VS Code

Écrire, vérifier et déboguer des programmes [Feron](https://sublime-lightseagreen-crow-93.hostingersite.com),
le langage de programmation en français.

![Un programme Feron arrêté par le débogueur](https://raw.githubusercontent.com/fwinflo2-maker/feron/main/editeurs/vscode/images/debogueur.png)

## Commencer

1. [Installez Feron](https://sublime-lightseagreen-crow-93.hostingersite.com/telecharger) 0.8 ou une version plus récente.
2. Relancez VS Code et ouvrez un fichier `.fe`.
3. Appuyez sur F5.

Si VS Code ne trouve pas Feron, donnez son chemin complet dans le réglage « Feron : Commande ».

## Ce que fait l'extension

- **Erreurs pendant la saisie**, avec une aide pour les corriger.
- **Complétion** des mots du langage, des noms visibles, des membres d'un module et de ceux d'un objet
  (Feron 0.11 pour les objets). Les accents sont facultatifs : `enumer` propose `énumérer`.
- **Navigation** : aide au survol, définition, emplois et plan du fichier.
- **Renommage** dans tous les fichiers du dossier, membres d'une classe compris. Dans le doute, rien n'est changé et la raison est donnée.
- **Mise en page** du fichier.
- **Débogueur** : points d'arrêt avec ou sans condition, pas à pas, variables que l'on peut changer,
  arrêt sur erreur. Dans la console de débogage, `pourquoi x` dit d'où vient la valeur de `x`.

## Limites

- La complétion d'un objet demande que sa classe se déduise du programme : `livre = Livre(...)`. Sinon, elle
  propose les méthodes connues, sans pouvoir choisir.
- Un fichier jamais enregistré a les couleurs, mais pas les erreurs.
- Dans un dossier non approuvé, seules les couleurs sont actives.

## Vos données

L'extension n'envoie rien. Tout se passe entre VS Code et le programme `feron` de votre ordinateur.

[Signaler un problème](https://github.com/fwinflo2-maker/feron/issues) ·
[Documentation](https://sublime-lightseagreen-crow-93.hostingersite.com/docs) ·
[Code source](https://github.com/fwinflo2-maker/feron/tree/main/editeurs/vscode)

---

**In English:** language support for Feron, a programming language written in French: diagnostics,
completion, navigation, project-wide rename, formatting and a debugger. Requires Feron 0.8 or later.
