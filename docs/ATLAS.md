# Atlas

Atlas est le cadre web de Feron, avec son propre moteur en Rust. Il a son dépôt : [fwinflo2-maker/atlas](https://github.com/fwinflo2-maker/atlas). C'est là que se trouvent le [guide](https://github.com/fwinflo2-maker/atlas/blob/main/docs/GUIDE.md), la [mise en service](https://github.com/fwinflo2-maker/atlas/blob/main/docs/SERVICE.md) et l'explication du [moteur](https://github.com/fwinflo2-maker/atlas/blob/main/docs/MOTEUR.md).

```
feron atlas nouveau mon-site
cd mon-site
feron atlas développer
```

Il est compris dans Feron, à partir de la 0.14.0. `feron/atlas` en est une copie : corrigez Atlas dans son dépôt, puis prenez la nouvelle version ici.

```
bash outils/prendre_atlas.sh
bash outils/prendre_atlas.sh --vérifier
```

`feron/atlas/REVISION` dit laquelle est là, et chaque essai sur GitHub vérifie que la copie lui est fidèle. Le raccord tient dans `feron/src/atlas.rs`.
