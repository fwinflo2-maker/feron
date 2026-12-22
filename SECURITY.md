# Sécurité

N'ouvrez pas de question publique pour une faille. Employez « Report a
vulnerability » dans l'onglet Security du dépôt GitHub, avec un programme qui la
montre et la version (`feron --version`).

Le projet a un seul mainteneur : pas de délai garanti, mais une faille passe avant
tout le reste.

Versions corrigées : la dernière publiée seulement.

Avant de signaler, lisez ce que Feron ne promet pas dans
[Garanties](docs/GARANTIES.md) : `--isolé` n'est pas un bac à sable, et une
bibliothèque Python a tous les droits de l'utilisateur. Contourner `--isolé` pour
lire un fichier est tout de même un défaut à signaler.
