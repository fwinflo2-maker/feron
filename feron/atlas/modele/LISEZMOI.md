# MON_SITE

Un site écrit en Feron, avec Atlas.

```
feron atlas développer
```

| Dossier | Contenu |
| --- | --- |
| `pages` | une page par dossier : `pages/contact/page.fe` répond à `/contact` |
| `composants` | ce que plusieurs pages partagent |
| `public` | images, styles et autres fichiers, servis tels quels |
| `tests` | les essais, lancés par `feron tester` |

Pour le mettre en service : `feron atlas servir --hôte 0.0.0.0`, derrière un serveur qui
fournit HTTPS. Donnez alors une clé à garder secrète dans la variable `ATLAS_SECRET`.
