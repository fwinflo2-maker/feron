import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { DEPOT_ATLAS } from "@/lib/atlas";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Atlas, créer un site web",
  description: "Créer un site avec Atlas : pages par fichiers, composants vivants, formulaires, scènes 3D, essais et mise en service.",
};

export default function DocAtlas() {
  return (
    <>
      <h1>Atlas, créer un site web</h1>
      <p className="chapo">Un dossier donne une adresse, une fonction donne une page. Atlas est compris dans Feron.</p>
      <p>
        <Link href="/atlas">Voir ce qu'on peut en faire</Link>, avec sept sites et leur code.
      </p>

      <h2>Commencer</h2>
      <Code langue="texte">{`feron atlas nouveau mon-site
cd mon-site
feron atlas développer`}</Code>
      <p>
        Ouvrez l'adresse affichée. Changez un fichier et enregistrez : la page suit. Une faute s'y affiche avec sa ligne. Dans{" "}
        <Link href="/docs/ide">Feron IDE</Link>, « Un site avec Atlas » fait la même chose et montre le site à côté du code.
      </p>

      <h2>Une page</h2>
      <p>
        Le fichier <code>pages/bonjour/[nom]/page.fe</code> répond à <code>/bonjour/Awa</code> :
      </p>
      <Code langue="feron">{`depuis atlas importer Page, titre1


fonction page(demande, nom):
    retourner Page(titre1(f"Bonjour {nom} !"), titre=nom)`}</Code>
      <Tableau
        titres={["Fichier", "Rôle"]}
        lignes={[
          ["`page.fe`", "La page de ce dossier"],
          ["`cadre.fe`", "Ce qui entoure les pages du dossier : en-tête, menu, pied"],
          ["`garde.fe`", "Décide qui entre"],
          ["`route.fe`", "Une adresse pour les programmes, avec `GET`, `POST`…"],
          ["`introuvable.fe`, `erreur.fe`", "Les pages 404 et 500"],
        ]}
      />
      <p>
        Un texte tapé par un visiteur s'affiche toujours tel quel : il ne peut pas devenir du HTML. <code>brut(…)</code> fait
        exception ; n'y mettez que ce que vous avez écrit.
      </p>

      <h2>Une page qui réagit</h2>
      <p>
        Un composant <code>Vivant</code> garde un état et se redessine à chaque geste. Vous n'écrivez pas de JavaScript :
      </p>
      <Code langue="feron">{`depuis atlas importer Vivant, bouton


classe Compteur hérite de Vivant:
    événements = ["plus"]

    fonction __créer__(soi):
        soi.nombre = 0

    fonction plus(soi):
        soi.nombre += 1

    fonction rendu(soi):
        retourner bouton(soi.nombre, clic="plus")`}</Code>
      <p>
        L'état voyage dans la page, signé. Le visiteur peut renvoyer un état ancien, pas en inventer un : vérifiez un prix ou un stock
        dans vos données, au moment de la commande.
      </p>

      <h2>Une scène en 3D</h2>
      <Code langue="feron">{`depuis atlas importer boîte, cylindre, scène, sphère

scène(
    "Un arbre sur une pelouse",
    boîte(6, 0.3, 6, 0.1, couleur="#9cc777"),
    cylindre(0.15, 1.5, place=(0, 0.9, 0), couleur="#7a4f35"),
    sphère(0.9, place=(0, 2.2, 0), couleur="#3f8f5b"),
    distance=14,
)`}</Code>
      <p>
        Il y a aussi <code>anneau</code>, <code>tournage</code> pour un vase ou une bouteille, et <code>groupe</code>. Dans un composant
        vivant, les formes glissent d'un état à l'autre. La description, en premier, est lue à qui ne voit pas la scène. Prévoyez
        toujours un bouton pour ce qu'elle permet de choisir.
      </p>
      <p>Une scène demande un navigateur avec WebGL 2. Les modèles tout faits (glTF) ne se chargent pas encore.</p>

      <h2>Un formulaire</h2>
      <Code langue="feron">{`depuis atlas importer action, bouton, champ, formulaire, rediriger


@action
fonction entrer(demande):
    demande.session["nom"] = demande.champs["nom"]
    rediriger("/")


fonction page(demande):
    retourner formulaire(entrer, champ("nom", "Votre nom"), bouton("Entrer"))`}</Code>
      <p>La session est un dictionnaire gardé trente jours, dans un cookie signé. Le visiteur peut la lire : n'y mettez pas de secret.</p>

      <h2>Essayer sans ouvrir de navigateur</h2>
      <Code langue="feron">{`depuis atlas importer Site
depuis attentes importer égal


fonction test_accueil():
    égal(Site().demander("GET", "/").code, 200)`}</Code>
      <p>
        <code>feron tester</code> lance ces essais.
      </p>

      <h2>Mettre en service</h2>
      <Code langue="texte">feron atlas servir --hôte 0.0.0.0 --port 3000</Code>
      <ol>
        <li>Placez devant Atlas un serveur comme Caddy ou nginx : il apporte HTTPS et la compression.</li>
        <li>
          Donnez une clé longue et secrète dans la variable <code>ATLAS_SECRET</code>. Elle signe les sessions.
        </li>
        <li>Gardez vos données dans des fichiers ou une base : la mémoire du moteur disparaît à l'arrêt.</li>
      </ol>
      <p>
        Un site sans session ni formulaire peut s'écrire d'avance avec <code>feron atlas construire</code>. Le dossier{" "}
        <code>sortie</code> se pose chez n'importe quel hébergeur.
      </p>
      <p className="note">
        <strong>Pas encore :</strong> les fichiers envoyés par un formulaire, les WebSockets, et HTTPS sans serveur devant.
      </p>

      <h2>Aller plus loin</h2>
      <ul>
        <li>
          <a href={`${DEPOT_ATLAS}/blob/main/docs/GUIDE.md`}>Le guide complet</a>
        </li>
        <li>
          <a href={`${DEPOT_ATLAS}/blob/main/docs/SERVICE.md`}>La mise en service et ses bornes</a>
        </li>
        <li>
          <a href={`${DEPOT_ATLAS}/tree/main/exemples`}>Les sites d'exemple</a>
        </li>
      </ul>
    </>
  );
}
