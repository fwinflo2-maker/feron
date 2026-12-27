# L'accueil du site : la mise en récit

Branche `phase-19-libre`, 27 décembre 2026. La charte est inchangée.

## Ce qui a été ajouté

| Partie | Ce qu'on voit | Fichier (`site/`) |
|---|---|---|
| Fil des chapitres | Repères cliquables à droite, barre de lecture en haut, arrivées au défilement, boutons aimantés | `components/Recit.tsx` |
| Ouverture | Le nom FERON, le titre mot à mot, le sol en perspective, le F vivant, la chaîne du moteur au-dessus de l'établi avec les vrais comptes de jetons et d'instructions | `components/Titre.tsx`, `components/Etabli.tsx` |
| Six traits | Ce qui distingue Feron, avec un lien vers chaque démonstration | `components/Traits.tsx` |
| Moteur | Sur grand écran, la scène s'épingle et le défilement fait avancer l'instruction | `components/Moteur.tsx` |
| Technologie | Cinq étages faits des vrais fichiers de l'interpréteur | `components/Machine.tsx` |
| Console | Numéros de ligne, ligne fautive, état, arbre dessiné | `components/Console.tsx` |
| Métiers | Une image par public, tirée de la sortie réelle du programme | `components/Visuel.tsx` |
| Bibliothèques | Une constellation qui suit le domaine choisi | `components/Bibliotheques.tsx` |
| Générations | Cinq portes avec leur état exact, qui ouvrent la trajectoire | `components/Portes.tsx` |
| Téléchargement | Un panneau par système, avec la copie de chaque empreinte SHA-256 | `components/Telecharger.tsx` |

Les styles de mise en scène sont dans `app/immersif.css`.

## Dépendances

Aucune ajoutée. CSS et le canevas existant suffisent : ni Motion, ni GSAP, ni Three.js.

## Mouvement réduit et accessibilité

Avec « réduire les animations », tout est affiché fini, le moteur ne s'épingle pas et la barre de lecture disparaît. L'essai contrôle les règles WCAG 2.1 AA (axe) à 375 et 1440 pixels, et la largeur de page à 375, 768, 1024, 1440 et 1920.

## Vérification

`gh workflow run apercu-site.yml --ref phase-19-libre` : types, exemples, construction, ESLint, essais dans Chromium, captures et mesures comparées au site en ligne. Rien ne se construit sur la machine de travail.

Mesures du 27 décembre 2026, sur une machine de GitHub (elles comparent, elles ne promettent rien) :

| | JavaScript | CSS | Total | Décalage (CLS) |
|---|---|---|---|---|
| 1440, en ligne | 182 Ko | 25 Ko | 459 Ko | 0,019 |
| 1440, branche | 186 Ko | 27 Ko | 485 Ko | 0,008 |
| 375, en ligne | 182 Ko | 24 Ko | 444 Ko | 0,028 |
| 375, branche | 186 Ko | 27 Ko | 477 Ko | 0,018 |

## Limites

- Le plus grand affichage (LCP) reste entre 8 et 10 secondes sur la machine d'essai, avant comme après : l'élément mesuré est une lettre du F vivant, qui s'assemble lentement. D'une exécution à l'autre il varie d'environ une seconde ; sur téléphone il a été mesuré de 0,6 à 1 seconde plus tard que sur le site en ligne. Cause non établie.
- L'épinglage du moteur demande au moins 1001 pixels de large et 720 de haut.
- Le fil des chapitres n'apparaît qu'au-dessus de 1400 pixels de large.
- Essais faits dans Chromium seulement : ni Firefox, ni Safari, ni appareil réel. La barre de lecture et deux effets liés au défilement manquent aux navigateurs sans `animation-timeline`.
