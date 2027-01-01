# L'escargot dans le puits

Un escargot est au fond d'un puits. Chaque jour il grimpe de `montée` mètres, et chaque nuit il glisse
de `glissade` mètres. Il sort dès qu'il atteint le bord : ce jour-là, il ne glisse plus.

Écrivez la fonction `jours_pour_sortir(profondeur, montée, glissade)`, qui rend le numéro du jour où il
sort, ou `rien` s'il ne sortira jamais. Les trois nombres sont des entiers ; `profondeur` et `montée` sont
plus grands que zéro, `glissade` est positif ou nul.

Exemple : `jours_pour_sortir(10, 3, 2)` donne 8.
