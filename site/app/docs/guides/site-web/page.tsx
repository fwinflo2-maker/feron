import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { ExemplePython } from "../../_python";

export const metadata: Metadata = {
  title: "Créer un site web",
  description: "Créer un petit site avec Flask et Feron : pages, adresses, formulaire, essais et mise en ligne.",
};

export default function GuideSite() {
  return (
    <>
      <h1>Créer un site web</h1>
      <p className="chapo">
        Répondre à une adresse, recevoir un formulaire et vérifier le tout, avec Flask et des fonctions Feron.
      </p>
      <Code langue="texte">{`feron nouveau boutique-web
cd boutique-web
feron installer flask`}</Code>

      <h2>1. Une adresse, une fonction</h2>
      <p>
        <code>@app.route</code> est un <Link href="/docs/decorateurs">décorateur</Link> : il associe une adresse à la
        fonction qui suit. Ce que la fonction retourne est envoyé au navigateur. <code>{"<produit>"}</code> dans l'adresse
        devient un argument.
      </p>
      <ExemplePython nom="site_web" />
      <p>
        Lancez <code>feron site_web.feron</code>, puis ouvrez <code>http://127.0.0.1:5000</code>. Ctrl + C arrête le
        serveur. <code>jsonify</code> répond en JSON, pour un autre programme ; le nombre 404 signale une adresse
        introuvable.
      </p>

      <h2>2. Vérifier sans navigateur</h2>
      <p>
        Flask sait simuler des requêtes. Le site n'a pas besoin d'être lancé, puisque <code>app.run</code> est protégé par{" "}
        <code>__name__</code>.
      </p>
      <ExemplePython nom="essai_site_web" />

      <h2>3. Recevoir un formulaire</h2>
      <p>
        La même adresse affiche la page et reçoit le formulaire. Après l'envoi, une redirection évite de publier deux
        fois si le visiteur recharge la page.
      </p>
      <ExemplePython nom="carnet_web" />
      <p>
        Le modèle entre accolades doubles est celui de Jinja, livré avec Flask. Il neutralise les balises écrites par un
        visiteur, ce que cet essai vérifie :
      </p>
      <ExemplePython nom="essai_carnet_web" />

      <h2>4. Avant de mettre en ligne</h2>
      <ul>
        <li>
          <code>app.run</code> est prévu pour travailler sur son ordinateur. En ligne, un serveur d'application le
          remplace, comme Waitress, que l'on appelle depuis le programme.
        </li>
        <li>
          La liste <code>messages</code> disparaît à l'arrêt : gardez les données dans une{" "}
          <Link href="/docs/guides/base-de-donnees">base</Link>.
        </li>
        <li>
          N'assemblez jamais du HTML avec un texte venu d'un visiteur : passez par un modèle.
        </li>
        <li>
          Activer le mode de mise au point de Flask en ligne permettrait à un inconnu d'exécuter du code : laissez-le
          éteint.
        </li>
      </ul>

      <h2>Les pièges courants</h2>
      <ul>
        <li>
          Une fonction qui ne retourne rien : Flask signale une erreur. Chaque adresse doit donner une réponse.
        </li>
        <li>
          Deux fonctions du même nom pour deux adresses : Flask refuse la seconde. Donnez-leur des noms différents.
        </li>
        <li>
          Un outil qui charge l'application par son nom Python, comme <code>flask run</code>, ne lit pas les fichiers{" "}
          <code>.feron</code> : lancez toujours le programme avec <code>feron</code>.
        </li>
      </ul>
    </>
  );
}
