import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { DEPOT } from "@/lib/site";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Feron UI, applications graphiques",
  description: "Écrire une application à fenêtres en Feron avec le module écran : premier programme, éléments, tests et limites.",
};

export default function FeronUI() {
  return (
    <>
      <h1>Feron UI</h1>
      <p className="chapo">Des applications graphiques écrites en Feron, peintes par un moteur écrit pour Feron.</p>
      <p className="note">
        <strong>Prototype expérimental, sous Windows.</strong> Feron UI est arrivé dans la{" "}
        <Link href="/telecharger">version 0.5.0</Link> et tout peut encore changer. Essayé sous Windows 11, sur un
        seul ordinateur. La console de ce site ne l'exécute pas.
      </p>

      <p>
        Vous préférez dessiner ? Le <Link href="/docs/concepteur">concepteur visuel</Link> place les éléments à la souris et
        écrit le code pour vous.
      </p>

      <h2>Un premier programme</h2>
      <p>
        Enregistrez ceci dans <code>accueil.fe</code>, puis lancez <code>feron accueil.fe</code>.
      </p>
      <Code>{`importer Bouton, Colonne, Texte, Titre, lancer depuis écran

état = {"nombre": 0}
toujours message = f"{état['nombre']} passages"

fonction compter():
    état["nombre"] += 1

fonction vue():
    renvoyer Colonne(
        Titre("Accueil"),
        Texte(message),
        Bouton("Ajouter", compter, variante="principal"),
        espace=16, intérieur=24,
    )

lancer(vue, "Accueil", 480, 320)`}</Code>
      <p>
        Une <strong>vue</strong> est une fonction qui décrit ce qu'il faut montrer. Après chaque action, elle est décrite à
        nouveau ; le moteur compare et ne repeint que ce qui a changé.
      </p>
      <p>
        Pour un morceau qui garde son état, héritez de <code>Composant</code> et écrivez <code>rendu(soi)</code>. Dans une liste
        qui change d'ordre, donnez une <code>clé</code> à chaque élément.
      </p>
      <figure className="capture">
        <img src="/ecran/gestion-clair.webp" width={1120} height={740} loading="lazy" alt="Application de gestion : trois indicateurs, les ventes de chaque mois en barres et les dernières commandes." />
        <figcaption>Une application de gestion écrite en Feron. Image produite par le moteur ; les données sont inventées.</figcaption>
      </figure>

      <h2>Les éléments</h2>
      <Tableau
        titres={["Pour", "Éléments"]}
        lignes={[
          ["Placer", "`Colonne`, `Ligne`, `Grille`, `Pile`, `Défilant`, `Ressort`, `Carte`, `Séparateur`"],
          ["Montrer", "`Texte`, `Titre`, `Indicateur`, `Progression`, `Courbe`, `Barres`, `Tableau`"],
          ["Agir", "`Bouton`, `Champ`, `Case`, `Curseur`, `Choix`, `Dialogue`"],
        ]}
      />
      <figure className="capture">
        <img src="/ecran/galerie.webp" width={1060} height={720} loading="lazy" alt="Galerie des composants : boutons, curseur, barre de progression, champs, cases à cocher et dialogue." />
        <figcaption>
          <a href={`${DEPOT}/tree/main/applications/galerie`}>La galerie</a> montre les composants dans les quatre thèmes.
        </figcaption>
      </figure>

      <h3>Options communes</h3>
      <Tableau
        titres={["Famille", "Options"]}
        lignes={[
          ["Taille", "`largeur`, `hauteur` (en points ou `\"50%\"`), `largeur_min`, `largeur_max`, `hauteur_min`, `hauteur_max`, `grandir`"],
          ["Place", "`espace`, `intérieur`, `aligner`, `répartir`, `retour`, `défiler`, `colonnes`, `largeur_case`, `haut`, `droite`, `bas`, `gauche`"],
          ["Aspect", "`fond`, `couleur`, `bordure`, `rayon`, `ombre`, `opacité`, `taille`, `gras`, `abréger`"],
          ["Mouvement", "`animer`, en millisecondes ; coupé si Windows demande de réduire les animations"],
        ]}
      />
      <p>
        Une option inconnue est une erreur qui la nomme. Les couleurs d'un thème ont un nom (<code>"surface"</code>,{" "}
        <code>"accent"</code>, <code>"discret"</code>, <code>"danger"</code>…). Quatre thèmes : <code>clair</code>,{" "}
        <code>sombre</code>, <code>papier</code>, <code>contraste</code>.
      </p>

      <h2>La fenêtre</h2>
      <p>
        <code>lancer(vue, titre, largeur, hauteur)</code> ouvre une fenêtre. Elle accepte aussi <code>thème</code>,{" "}
        <code>raccourcis</code> (par exemple <code>{`{"ctrl+n": nouveau}`}</code>), <code>rythme</code>,{" "}
        <code>au_rythme</code> et <code>logo</code>, une image PNG montrée au coin de la fenêtre et dans la barre des tâches. Pour plusieurs fenêtres : <code>Fenêtre(…)</code> pour chacune, puis{" "}
        <code>suivre_fenêtres()</code>.
      </p>

      <h2>Tester sans fenêtre</h2>
      <p>
        <code>Essai</code> emploie le même moteur que la fenêtre et agit comme une personne.
      </p>
      <Code>{`importer Bouton, Champ, Colonne, Essai, Texte depuis écran

état = {"nom": "", "envoyé": faux}

fonction nommer(nom):
    état["nom"] = nom

fonction envoyer():
    état["envoyé"] = vrai

fonction vue():
    renvoyer Colonne(
        Champ("Nom", état["nom"], nommer),
        Bouton("Envoyer", envoyer, désactivé=état["nom"] == ""),
        Texte("reçu") si état["envoyé"] sinon rien,
    )

essai = Essai(vue)
essai.remplir("Nom", "Awa")
essai.cliquer("Envoyer")
afficher(essai.contient("reçu"), état["nom"])`}</Code>
      <Code langue="texte">{`vrai Awa`}</Code>
      <p>
        On a aussi <code>toucher</code> (clavier), <code>dimensionner</code>, <code>lire</code>, <code>capturer("image.png")</code>{" "}
        et <code>mesures()</code>.
      </p>

      <h2>Longues listes</h2>
      <p>
        <code>ListeLongue(nombre, ligne, hauteur=40)</code> ne décrit que les lignes visibles : <code>ligne(rang)</code> en
        décrit une. Toutes les lignes ont la même hauteur. Au-delà d'environ mille éléments visibles à la fois, une action peut
        saccader.
      </p>

      <h2>Glisser-déposer</h2>
      <p>
        <code>déplaçable</code> donne le texte remis à qui reçoit l'élément, <code>au_dépôt</code> la fonction appelée, et{" "}
        <code>dépôt</code> l'endroit où l'on peut lâcher : <code>"dans"</code>, <code>"autour"</code> ou <code>"partout"</code>.
        Prévoyez toujours un autre moyen que la souris.
      </p>

      <h2>Outils</h2>
      <ul>
        <li>
          <strong>F12</strong> montre le contour, la taille et le nom de l'élément sous la souris.
        </li>
        <li>
          <code>feron suivre app.fe</code> relit les fichiers modifiés sans fermer la fenêtre.
        </li>
        <li>
          <code>feron profiler app.fe</code> donne, à la fermeture, le temps de chaque fonction.
        </li>
        <li>
          <code>feron concevoir vue.fe</code> ouvre le <Link href="/docs/concepteur">concepteur visuel</Link> : on pose les éléments à la souris et il écrit un
          programme Feron lisible. Il ne gère pas encore les listes, les conditions ni les couleurs.
        </li>
      </ul>
      <figure className="capture">
        <img src="/ecran/concepteur.webp" width={1180} height={760} loading="lazy" alt="Le concepteur : la liste des éléments à gauche, la page au centre, les réglages de l'élément choisi à droite." />
        <figcaption>Le concepteur, lui-même écrit en Feron.</figcaption>
      </figure>

      <h2>Accessibilité</h2>
      <p>
        Tout s'emploie au clavier, le focus est visible, et le moteur décrit chaque élément à Windows (rôle, nom, valeur).
        Aucun lecteur d'écran réel n'a encore été essayé, ni par une personne aveugle : ne présentez pas une application comme
        accessible.
      </p>

      <h2>Limites</h2>
      <ul>
        <li>Pas de fenêtre sous Linux ni macOS, ni dans un navigateur ou sur téléphone.</li>
        <li>Pas d'écriture de droite à gauche, de ligatures, ni de saisie composée (chinois, japonais).</li>
        <li>Pas de toucher, de menus, de plein écran, ni d'images dans la vue.</li>
        <li>Un long calcul fige la fenêtre : les actions s'exécutent l'une après l'autre.</li>
      </ul>
      <p>
        L'architecture, les mesures et les choix techniques sont dans{" "}
        <a href={`${DEPOT}/blob/main/docs/ECRAN.md`}>le document du dépôt</a>. Voir aussi{" "}
        <Link href="/docs/version-0-5">les nouveautés de la 0.5</Link>.
      </p>
    </>
  );
}
