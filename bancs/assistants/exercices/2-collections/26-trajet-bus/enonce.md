# Le trajet en bus

Écrivez la fonction `trajet(réseau, départ, arrivée)`. `réseau` associe chaque arrêt à la liste des arrêts où l'on peut
aller directement ; une liaison ne se prend que dans le sens donné.

La fonction rend la liste des arrêts du trajet qui en compte le moins, départ et arrivée compris, ou `rien` si
l'arrivée ne peut pas être atteinte. Si le départ est aussi l'arrivée, elle rend une liste d'un seul arrêt. Chaque
arrêt cité est une clé du réseau. Dans les essais, le plus court trajet est toujours unique.

Exemple : avec `{"Gare": ["Marché", "Port"], "Marché": ["Port"], "Port": ["Phare"], "Phare": []}`, aller de `"Gare"` à
`"Phare"` donne `["Gare", "Port", "Phare"]`.
