# Ce que l'on reproche aux langages

Relevé fait en décembre 2026 dans des enquêtes, des forums et des études. Il a servi à choisir les
derniers ajouts de Feron. Une plainte fréquente ne prouve pas un défaut, et une réponse de Feron ne le
rend pas meilleur en tout : la dernière partie dit ce qui manque.

## Les plaintes, et ce que Feron y répond

| Plainte | Où elle revient | Dans Feron |
| --- | --- | --- |
| Pas d'énumérations sûres | [Go](https://go.dev/blog/survey2025) | `énumération`, nouveau |
| Un choix oublie un cas sans le dire | [Python](https://discuss.python.org/t/how-should-i-terminate-if-elif-elif-when-all-options-are-exhausted/31796) | `selon` échoue, et `feron verifier` nomme les cas oubliés, nouveau |
| La valeur nulle | [Java](https://rollbar.com/blog/most-common-java-exceptions/), [JavaScript](https://2025.stateofjs.com/en-US/features/) | `x à défaut y`, nouveau ; pas de conversion silencieuse de `rien` |
| Des erreurs avalées | [étude de pannes, OSDI 2014](https://www.eecg.utoronto.ca/~stumm/Papers/Yuan-OSDI-14.pdf) | avertissement sur `rattraper:` suivi de `rien`, nouveau |
| Une fonction créée dans une boucle voit la dernière valeur | [Go avant 1.22](https://go.dev/blog/loopvar-preview), [Python](https://wiki.python.org/moin/PythonWarts) | avertissement, nouveau ; la règle du langage n'a pas changé |
| `if err != nil` à chaque appel | [Go](https://go.dev/blog/survey2025), [dev.to](https://dev.to/jess/what-do-you-dislike-about-your-favorite-language-188g/comments) | une erreur remonte seule ; `rattraper` où l'on sait quoi faire |
| Dates pénibles, bibliothèque standard mince | [JavaScript](https://2025.stateofjs.com/en-US/features/) | dates, fuseaux, fichiers, réseau et tests fournis |
| Environnements et paquets | [Python](https://news.ycombinator.com/item?id=20672051) | versions verrouillées dans le projet, sans environnement à activer |
| Complexité, compilation lente | [Rust](https://blog.rust-lang.org/2026/03/02/2025-State-Of-Rust-Survey-results) | peu de mots, exécution directe ; Rust garde la vitesse et ses garanties |

## Ce que Feron ne règle pas encore

- Pas de générateurs : une fonction rend une collection entière.
- Pas de chaînage comme `a?.b` : `à défaut` agit sur une valeur, pas sur un attribut absent.
- `selon` compare des valeurs et des classes ; il n'ouvre pas les listes ni les objets.
- `feron verifier` ne voit un membre oublié que si tous les cas nomment la même énumération.
- Pas de compilation en code machine : un calcul long va plus vite en Rust, en C ou en Go.

Le choix et ses limites : [FER-0003](propositions/FER-0003-choix-et-enumerations.md).
