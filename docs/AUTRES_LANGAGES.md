# Les bibliothèques des autres langages

Feron emploie les bibliothèques de Python, JavaScript, Java, PHP, Ruby, C# et C. L'écriture est la même partout.

```python
importer lodash depuis javascript
importer Carbon depuis php.Carbon
importer ArrayList depuis java.util

afficher(lodash.chunk([1, 2, 3, 4, 5], 2))
afficher(Carbon.create(2026, 12, 31).addDay().toDateString())
```

```text
[[1, 2], [3, 4], [5]]
2027-01-01
```

Expérimental, à partir de la 0.14.0.

## Ce qu'il faut sur l'ordinateur

| Langage | Module | Programme employé |
| --- | --- | --- |
| Python | rien à préciser : `importer numpy` | Python |
| JavaScript | `javascript` | Node |
| Java | `java` | le JDK, 11 ou plus récent |
| PHP | `php` | PHP |
| Ruby | `ruby` | Ruby |
| C# | `csharp` | PowerShell : déjà là sous Windows, `pwsh` ailleurs |
| C | `c` | Python |

Un programme qui n'importe rien d'un langage n'a pas besoin de lui.

## Installer

```
feron installer npm:lodash
feron installer composer:nesbot/carbon
feron installer gem:kramdown
feron installer maven:com.google.code.gson:gson:2.11.0
feron installer nuget:Newtonsoft.Json
```

npm, Composer et RubyGems installent aussi ce dont la bibliothèque dépend. Pour Maven et NuGet, Feron prend la bibliothèque seule : ajoutez ses dépendances une à une.

La liste s'écrit dans `langages.txt`. Sur une autre machine, `feron installer` la relit. `feron lister` la montre, `feron désinstaller npm:lodash` en retire une.

## Importer

| Vous écrivez | Vous recevez |
| --- | --- |
| `importer lodash depuis javascript` | le module `lodash` |
| `importer basename depuis javascript.path` | une fonction de ce module |
| `importer javascript` puis `javascript.charger("@equipe/outil")` | un module dont le nom ne s'écrit pas en Feron |
| `importer ArrayList depuis java.util` | une classe d'un paquet |
| `importer strtoupper depuis php` | une fonction de PHP |

Un fichier du projet qui s'appelle `php.fe` ou `java.fe` passe avant.

## Employer

- Une classe s'appelle comme en Feron : `ArrayList([3, 1, 2])`. Attributs, méthodes, `[…]`, `pour`, `longueur`, `dans` et `est_un` marchent.
- Nombres, textes, booléens, listes et dictionnaires passent d'un langage à l'autre par copie. Le reste demeure dans son langage, et Feron en tient la poignée.
- Une fonction de Feron peut être donnée à une bibliothèque : `liste.sort(fonction(a, b): b - a)`.
- `attendre` attend une promesse JavaScript ou une tâche C#.
- Une erreur du langage devient une `ErreurLangage`, à rattraper avec `sauf ErreurLangage comme e:`.

## Limites

- Chaque langage tourne dans son propre programme, lancé au premier import. Un appel coûte un aller-retour : donnez une liste entière plutôt que mille valeurs une à une.
- Un objet d'un langage ne se donne pas à un autre. Passez par des valeurs de Feron.
- Un nombre `exact` se convertit d'abord, avec `décimal(…)` ou `texte(…)`.
- `--isolé` refuse ces langages, et une exécution qui les emploie ne se rejoue pas.
