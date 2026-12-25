# Publier l'extension VS Code

L'extension est [publiée](https://marketplace.visualstudio.com/items?itemName=nexus-technologiescorp.feron) depuis le 25 décembre 2026. Le paquet se fabrique avec :

    cd editeurs/vscode
    node construire.mjs

Il s'appelle `feron-VERSION.vsix`.

## Avant d'envoyer

- [ ] La version de Feron demandée par la fiche (0.8) est publiée et se télécharge.
- [ ] `node --test essais.mjs` et `node essais-reels.mjs` réussissent avec cette version.
- [ ] Les images de `README.md` sont dans la branche `main` : la place de marché les lit sur GitHub.
- [ ] `version` a augmenté dans `package.json`, et `CHANGELOG.md` dit ce qui change.
      Une version envoyée, même effacée, ne peut pas resservir.

## La première fois

Ces étapes demandent un compte Microsoft : seul son propriétaire peut les faire.

1. Ouvrir <https://marketplace.visualstudio.com/manage> et se connecter.
2. Choisir **Create publisher**.
   - **ID** : `nexus-technologiescorp`, exactement comme `publisher` dans `package.json`.
     Il ne peut plus changer ensuite. S'il est pris, en choisir un autre et corriger `package.json`
     et `reels/index.js` avant de refaire le paquet.
   - **Name** : le nom montré au public.
3. Dans la page de l'éditeur, ajouter une extension **Visual Studio Code** et déposer le fichier `.vsix`.
4. Attendre la fin du contrôle de Microsoft, puis installer l'extension depuis VS Code.

L'extension s'appelle alors `nexus-technologiescorp.feron` et s'installe avec :

    code --install-extension nexus-technologiescorp.feron

## Les fois suivantes

Refaire le paquet, puis le déposer au même endroit. Un envoi automatique depuis GitHub est
possible avec « Trusted Publishing », sans mot de passe gardé dans le dépôt. Les jetons globaux
d'Azure DevOps, eux, s'arrêtent le 27 janvier 2027 : ne rien construire dessus.

Source : [Publishing Extensions](https://code.visualstudio.com/api/working-with-extensions/publishing-extension),
lue le 25 décembre 2026.

## Après la publication

- Corriger [État](ETAT.md), [Feuille de route](FEUILLE_DE_ROUTE.md), `editeurs/vscode/LISEZMOI.md` et le site.
- Les éditeurs voisins de VS Code, comme Cursor, n'utilisent pas tous cette place de marché.
  [Open VSX](https://open-vsx.org) demande un autre compte.
