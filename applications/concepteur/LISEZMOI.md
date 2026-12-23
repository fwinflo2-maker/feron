# Concepteur visuel

Dessine une vue de Feron UI et l'écrit en Feron. Il est compris dans Feron :

    feron concevoir accueil.fe

Pour travailler sur le concepteur lui-même, depuis ce dossier :

    feron concepteur.fe accueil.fe
    feron tester

Le fichier obtenu s'emploie dans un programme :

    importer accueil
    lancer(fonction(): accueil.vue({"Nom": nom}, {"Envoyer": envoyer}))

`dessin.fe` lit et écrit les fichiers, `concepteur.fe` est l'interface. Guide :
[Feron UI](../../docs/ECRAN.md#concepteur-visuel).
