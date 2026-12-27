import type { Metadata } from "next";
import Link from "next/link";

export const metadata: Metadata = {
  title: "La version 0.12 en détail",
  description: "Feron IDE propose la suite du programme pendant la frappe : et le logo de votre application se pose d'un clic.",
};

export default function Version012() {
  return (
    <>
      <h1>La version 0.12 en détail</h1>
      <p className="chapo">Vous commencez une ligne, l'assistant propose la suite. Et votre application porte votre logo.</p>
      <p>
        Elle se trouve à la page <Link href="/telecharger">Télécharger</Link>. Le langage n'a pas changé : un programme de la 0.11.0
        marche tel quel.
      </p>

      <h2>La suite du programme, pendant la frappe</h2>
      <figure className="capture">
        <img src="/ecran/ide-suite.png" width={1280} height={800} alt="Feron IDE : sous la dernière ligne d'un programme, trois lignes grises proposent la suite. En bas, l'IDE rappelle que Tab l'accepte et Échap la refuse." />
        <figcaption>La suite paraît en gris. Elle n'entre dans le programme que si vous l'acceptez.</figcaption>
      </figure>
      <ul>
        <li>Marquez une pause en fin de ligne : la fin de la ligne, ou un petit bloc, s'affiche en gris.</li>
        <li>Tab l'accepte. Ctrl+Z la retire d'un seul coup.</li>
        <li>Échap la refuse. Vous pouvez aussi continuer à écrire.</li>
      </ul>
      <p>
        L'assistant reçoit les règles de Feron avec chaque demande, pour écrire <code>toujours</code> ou <code>tout ou rien</code>{" "}
        plutôt que du Python. La réponse peut prendre quelques secondes. Relisez-la avant de l'exécuter.
      </p>

      <p>
        Elle est expérimentale : nos essais automatiques emploient un assistant de remplacement, pas encore Claude Code lui-même.
      </p>

      <h3>L'activer</h3>
      <ol>
        <li>
          Dans <Link href="/docs/ide">Feron IDE</Link>, ouvrez le panneau Extensions et installez Claude Code, ou cliquez sur{" "}
          <strong>Mettre à jour</strong> si vous l'avez déjà.
        </li>
        <li>Connectez-vous avec votre compte Anthropic, dans un terminal, par le bouton du panneau.</li>
        <li>
          Cliquez sur <strong>Compléter pendant la frappe</strong>. L'IDE dit ce qui sera envoyé et attend votre accord.
        </li>
      </ol>
      <p className="note">
        <strong>Ce qui est envoyé.</strong> À chaque pause dans un programme Feron, le texte autour du curseur part chez Anthropic :
        6000 lettres avant et 2000 après, au plus. Vos autres fichiers ne partent pas. Chaque demande compte dans l'usage de votre
        compte. Un clic en bas de la fenêtre arrête tout.
      </p>

      <h2>Votre logo, au coin de la fenêtre</h2>
      <figure className="capture">
        <img src="/ecran/ide-logo.png" width={1280} height={800} alt="Feron IDE : la fenêtre dessinée porte un logo au coin gauche de sa barre, suivi de son titre. À droite, ses réglages." />
        <figcaption>La fenêtre dessinée ressemble à celle que verront vos utilisateurs.</figcaption>
      </figure>
      <ol>
        <li>Dans le dessin, cliquez sur <strong>Logo</strong>, au coin gauche de la fenêtre.</li>
        <li>Choisissez une image PNG. Elle s'affiche aussitôt.</li>
        <li>Lancez le programme : le logo est dans la fenêtre et dans la barre des tâches.</li>
      </ol>
      <p>
        L'IDE écrit le choix dans votre programme. Sans l'IDE, une option suffit :{" "}
        <code>lancer(vue, titre="Ma caisse", logo="logo.png")</code>.
      </p>

      <h2>Des extensions à jour d'un clic</h2>
      <p>
        Une extension livrée avec l'IDE montre <strong>Mettre à jour</strong> quand une nouvelle version existe.
      </p>
      <p>
        La version précédente : <Link href="/docs/version-0-11">la 0.11 en détail</Link>.
      </p>
    </>
  );
}
