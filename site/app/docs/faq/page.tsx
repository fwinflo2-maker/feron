import type { Metadata } from "next";
import Link from "next/link";
import { DEPOT } from "@/lib/site";

export const metadata: Metadata = {
  title: "Questions fréquentes",
  description: "Les réponses aux questions courantes sur Feron : usage, installation, Python, licence.",
};

export default function Questions() {
  return (
    <>
      <h1>Questions fréquentes</h1>
      <p className="chapo">Des réponses courtes, à jour pour la version actuelle.</p>

      <h2>Le langage</h2>
      <h3>Que peut-on faire avec Feron aujourd'hui ?</h3>
      <p>
        Écrire des programmes complets : variables, conditions, boucles, fonctions, listes, dictionnaires et gestion
        des erreurs. Les <Link href="/exemples">exemples</Link> en montrent seize. L'import de modules et NumPy arrivent
        en phase 3, selon la <Link href="/docs/feuille-de-route">feuille de route</Link>.
      </p>
      <h3>Feron est-il prêt pour un vrai projet ?</h3>
      <p>
        Pas encore. La version actuelle convient pour apprendre et pour de petits programmes. Elle ne lit pas de
        fichiers, n'a pas de modules et peut encore évoluer avant la version 1.
      </p>
      <h3>Pourquoi des mots-clés en français ?</h3>
      <p>
        Pour qu'un francophone lise un programme comme une phrase, sans apprendre l'anglais et la programmation en même
        temps.
      </p>
      <h3>Peut-on utiliser des accents ?</h3>
      <p>
        Oui, dans les textes et dans les noms. Le mot-clé <code>arrêter</code> s'écrit d'ailleurs avec son accent.
      </p>

      <h2>Python et Rust</h2>
      <h3>Feron est-il une traduction de Python ?</h3>
      <p>
        Non. C'est un langage à part, avec son propre interpréteur écrit en Rust. Il reprend les idées de Python qui
        ont fait leurs preuves, et s'en écarte sur{" "}
        <Link href="/docs/depuis-python">quelques points</Link>.
      </p>
      <h3>Faudra-t-il installer Python ?</h3>
      <p>
        Pas pour les programmes Feron. Seul l'appel de bibliothèques comme NumPy, prévu en phase 3, utilisera le Python
        installé sur l'ordinateur.
      </p>
      <h3>Feron est-il plus rapide que Python ?</h3>
      <p>
        Aucune mesure n'est encore publiée. Un comparatif de vitesse fait partie des critères de la version 1.
      </p>

      <h2>Le site et le code</h2>
      <h3>Mon code est-il envoyé quelque part ?</h3>
      <p>
        Non. L'interpréteur est téléchargé une fois, puis tout s'exécute dans votre navigateur. Un lien de partage
        contient le programme dans l'adresse elle-même, dans une partie que le navigateur n'envoie pas au serveur.
      </p>
      <h3>Le code source est-il ouvert ?</h3>
      <p>
        Oui, sous licence MIT, dans le <a href={DEPOT}>dépôt GitHub</a>. Vous pouvez le lire, le modifier et le
        réutiliser.
      </p>
      <h3>Comment signaler un problème ?</h3>
      <p>
        Ouvrez un ticket dans le <a href={`${DEPOT}/issues`}>suivi du dépôt</a>, avec le programme et le message
        obtenu.
      </p>
    </>
  );
}
