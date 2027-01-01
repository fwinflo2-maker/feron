# Le banc des assistants

Un assistant de programmation sait-il écrire du Feron ? Et `feron agent` l'aide-t-il vraiment ? Ce banc
répond par une mesure que chacun peut refaire : trente-deux exercices en français, des essais que
l'assistant ne voit pas, et un programme qui compte.

**Aucun résultat n'est publié pour l'instant.** Le banc est prêt ; aucun assistant n'a encore été mesuré.

## Les exercices

Ils sont écrits pour ce banc, et rangés du plus simple au plus difficile dans
[`bancs/assistants/exercices`](../bancs/assistants/exercices).

| Thème | Exercices | Ce qu'on y voit |
| --- | --- | --- |
| `1-bases` | 6 | conditions, boucles, calculs, textes |
| `2-collections` | 6 | listes, dictionnaires, tri, parcours d'un réseau |
| `3-classes` | 6 | état, héritage, égalité, texte d'un objet |
| `4-erreurs` | 6 | refuser, rattraper, toujours rendre, `exige` |
| `5-propre-a-feron` | 8 | `exact`, `à défaut`, `fiche`, `énumération`, `selon`, `toujours`, `tout ou rien`, `pourquoi` |

Chaque exercice est un dossier de quatre fichiers :

| Fichier | Rôle |
| --- | --- |
| `enonce.md` | la seule partie que reçoit l'assistant, avec la [consigne](../bancs/assistants/consigne.md) commune |
| `essais.fe` | les essais cachés, écrits en Feron |
| `solution.fe` | une solution de référence |
| `fausse.fe` | une réponse crédible, mais fausse : les essais doivent la refuser |

## La méthode

On compare deux conditions, avec le même assistant, les mêmes réglages et les mêmes demandes :

- **sans** : l'assistant ne reçoit que la demande ;
- **avec** : il reçoit la même demande et dispose de [`feron agent`](OUTILS.md#assistants-de-programmation),
  rien d'autre.

Une réponse est **réussie** si tous les essais de l'exercice passent. Il n'y a pas de demi-point. Sinon, le
programme dit pourquoi :

| Bilan | Sens |
| --- | --- |
| `fausse` | le programme tourne, mais un essai refuse son résultat |
| `erreur` | le programme s'arrête sur une erreur : nom, type, contrat… |
| `illisible` | erreur de syntaxe |
| `trop longue` | la limite de tours ou de temps est atteinte |
| `sans le mot demandé` | les essais passent, mais sans l'instruction que l'énoncé demande |
| `absente` | aucune réponse enregistrée ; elle compte comme un échec |

Les réponses s'exécutent en [mode isolé](GARANTIES.md#le-mode-isolé-nest-pas-un-bac-à-sable), sans fichiers,
ni réseau, ni Python, avec les limites de tours et de mémoire de `feron agent`. Ce mode n'est pas une protection du
système : relisez les réponses, ou exécutez-les dans un conteneur.

## Refaire la mesure

Il faut Python 3.9 ou plus, Feron, et une copie de ce dépôt. Le programme n'appelle aucun service et ne demande
aucune clé : c'est vous qui interrogez l'assistant.

**1. Écrire les demandes**, une par exercice :

```text
python feron/outils/mesurer_assistant.py demandes demandes
```

**2. Interroger l'assistant.** Pour chaque demande :

- ouvrez une conversation neuve, dans un dossier vide, **hors de ce dépôt** : il contient les solutions ;
- coupez la recherche sur le web et la mémoire d'une conversation à l'autre ;
- donnez le fichier tel quel, sans rien ajouter ni répondre ensuite ;
- enregistrez la dernière réponse sous le nom de l'exercice : `11-taxi.fe` pour le code seul, `11-taxi.md` pour
  la réponse entière. Dans un `.md`, le plus long bloc de code est retenu. Ne corrigez rien.

Pour la condition « avec », ajoutez seulement le serveur à la configuration de l'assistant :

```json
{"mcpServers": {"feron": {"command": "feron", "args": ["agent"]}}}
```

Un assistant payant est facturé par son fournisseur : il y a trente-deux demandes par passage.

**3. Ranger les passages.** Un passage est un dossier de réponses. Faites-en au moins trois par condition, car un assistant
ne répond pas deux fois la même chose. Dans chacun, `passage.json` dit d'où il vient ; son contenu est libre et
recopié dans le bilan :

```json
{"assistant": "nom et version exacte", "date": "2027-01-15", "condition": "avec", "réglages": "ceux d'origine"}
```

**4. Compter** :

```text
python feron/outils/mesurer_assistant.py mesurer chemin/vers/feron reponses/sans-1 reponses/avec-1 --sortie bilan.json
```

Le tableau donne une colonne par passage, par thème puis par exercice. Le bilan garde la version de Feron et
l'empreinte du banc : deux mesures ne se comparent que si les deux sont les mêmes.

## Publier un résultat

Un chiffre ne se publie qu'avec ce qui permet de le contredire : les réponses telles quelles, chaque `passage.json`, le
bilan, et tous les passages faits, pas seulement le meilleur. Les réponses se rangent dans
`bancs/assistants/reponses`.

## Ce que la mesure ne dit pas

- **Trente-deux exercices, c'est peu.** Un écart d'un ou deux exercices peut venir du hasard. Regardez s'il revient à
  chaque passage, et lesquels changent.
- **Ce sont de petits programmes**, d'une seule réponse. Le banc ne dit rien d'un grand projet, ni de la clarté du code.
- **« Avec » change deux choses à la fois** : l'assistant reçoit un guide, et il peut vérifier puis se corriger.
  L'écart mesure l'ensemble.
- **Les essais cachés sont publics.** Un assistant entraîné plus tard sur ce dépôt pourrait les avoir lus. Notez toujours
  la version et la date.
- **Le guide de `feron agent` et le banc ont le même auteur.** Le guide ne doit pas être écrit pour ces exercices : un
  changement se juge aussi sur d'autres programmes.
- **Un mot demandé est cherché dans le code**, sans juger s'il est bien employé. Les essais vérifient le résultat.

## Ce qui est contrôlé

À chaque changement du langage ou du banc, sous Linux et Windows, GitHub
[vérifie](../.github/workflows/banc-assistants.yml) que :

- chaque solution de référence passe ses essais ;
- chaque réponse fausse est refusée par un essai, et non par une faute de frappe ;
- une réponse vide, qui s'arrête aussitôt, qui remplace les vérifications ou qui ne finit pas n'est jamais comptée.

La même vérification se lance ainsi :

```text
python feron/outils/mesurer_assistant.py controle chemin/vers/feron
```

## Ajouter un exercice

Créez un dossier avec les quatre fichiers, au bon rang de son thème. L'énoncé doit dire tout ce que les essais vérifient. Si
l'exercice demande une instruction précise, la première ligne des essais la nomme : `# mots exigés : tout ou rien`. Un
exercice ajouté ou changé donne une nouvelle empreinte, donc une nouvelle série de mesures.
