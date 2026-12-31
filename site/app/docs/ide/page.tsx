import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Feron IDE",
  description: "Feron IDE en deux éditions : sur la base ouverte de VS Code sous trois systèmes, et une édition légère qui dessine les interfaces.",
};

export default function Ide() {
  return (
    <>
      <h1>Feron IDE</h1>
      <p className="chapo">Une fenêtre pour écrire, dessiner, exécuter et déboguer un programme Feron.</p>
      <p>
        Il existe en deux éditions, qui peuvent vivre côte à côte. Les deux contiennent Feron et Python, et sont encore expérimentales.{" "}
        <Link href="/telecharger#feron-ide">Télécharger Feron IDE</Link>.
      </p>
      <Tableau
        titres={["", "Feron IDE", "Feron IDE léger"]}
        lignes={[
          ["Pour", "Travailler toute la journée sur un projet", "Dessiner une interface, écrire un programme"],
          ["Systèmes", "Windows, macOS, Linux", "Windows"],
          ["Bâti sur", "La base ouverte de VS Code", "Rust et Feron UI"],
          ["Extensions", "Toutes celles d'Open VSX", "Les siennes, et les thèmes et extraits d'Open VSX"],
          ["Mode dessin", "Ouvre l'édition légère, sous Windows", "Compris"],
          ["Taille", "Plusieurs centaines de Mo", "Une vingtaine de Mo à télécharger"],
        ]}
      />

      <h2>Dessiner une interface</h2>
      <p>Avec l'édition légère, sous Windows.</p>
      <figure className="capture">
        <img src="/ecran/ide-dessin.png" width={1280} height={800} alt="Feron IDE : à gauche les éléments à poser et la structure de la page, au milieu le programme, à droite la page dessinée et les réglages du bouton choisi, entouré de poignées." />
        <figcaption>Le code et le dessin côte à côte. Chaque geste dans l'un change l'autre.</figcaption>
      </figure>
      <ol>
        <li>Ouvrez un fichier et appuyez sur F4 pour passer du code au dessin, puis aux deux côte à côte.</li>
        <li>Glissez un élément de la boîte à outils, à gauche, vers la page : le code s'écrit à mesure.</li>
        <li>Déplacez-le à la souris : il reste où vous le lâchez, et les autres ne bougent pas. Les flèches l'ajustent.</li>
        <li>Changez son texte et ses réglages, à droite.</li>
        <li>Cliquez sur <strong>Voir le code</strong> : le programme s'affiche à côté, à la ligne de l'élément choisi.</li>
        <li>Ctrl+Z annule un geste, comme une frappe.</li>
      </ol>
      <h3>Poser votre logo</h3>
      <figure className="capture">
        <img src="/ecran/ide-logo.png" width={1280} height={800} alt="Feron IDE : la fenêtre dessinée porte un logo au coin gauche de sa barre, suivi de son titre." />
        <figcaption>Le logo est au coin gauche de la fenêtre, comme vos utilisateurs le verront.</figcaption>
      </figure>
      <p>
        Cliquez sur <strong>Logo</strong>, au coin gauche de la fenêtre dessinée, puis sur une image PNG. Elle s'affiche aussitôt, et
        votre programme la montre aussi dans la barre des tâches. Un clic sur le titre permet de le changer.
      </p>
      <h3>Changer une taille</h3>
      <p>
        Choisissez un bouton, un champ, une grille ou un autre élément, puis tirez une des poignées qui l'entourent. Sa taille
        s'affiche et s'aligne sur celle de ses voisins. Échap abandonne ; deux clics sur un bord rendent la taille automatique.
      </p>
      <p>
        Les réglages, à droite, offrent aussi trois choix : <strong>Auto</strong> suit le contenu, <strong>Remplir</strong> prend
        toute la place, <strong>Fixe</strong> demande un nombre de points.
      </p>
      <h3>Dire ce que fait un bouton</h3>
      <p>
        Cliquez sur un bouton du dessin. Une liste propose des actions d'après les éléments présents : vider le champ « Nom »,
        montrer « Nom » dans un texte, faire avancer une barre. Votre choix s'écrit aussitôt dans le programme :
      </p>
      <Code langue="feron">{`fonction au_clic_envoyer():
    valeurs["Message"] = "Bonjour " + valeurs.obtenir("Nom", "")
    valeurs["Nom"] = ""`}</Code>
      <p>
        Dans une phrase, <code>{"{Nom}"}</code> est remplacé par ce que contient le champ. Un curseur, une case ou un champ peut agir
        aussi, quand sa valeur change. Ce que vous ajoutez à la main dans une de ces fonctions est gardé.
        Retirer un élément retire aussi sa fonction, sauf si elle contient des lignes écrites à la main ou sert à un autre élément.
      </p>
      <p>
        Le code reste la seule source : le dessin récrit la fonction <code>vue</code>, ces actions, la ligne qui importe{" "}
        <code>écran</code> et celle qui lance la vue. Il ne touche pas au reste. Voyez aussi{" "}
        <Link href="/docs/concepteur">le concepteur</Link>, qui ne fait que dessiner.
      </p>

      <h2>Travailler dans Feron IDE</h2>
      <figure className="capture">
        <img src="/ecran/ide-vscode-programme.webp" width={1600} height={601} alt="Feron IDE : un programme de boutique au centre, les fichiers du projet à gauche, et le terminal où le résultat s'affiche." />
        <figcaption>Un programme et son résultat, dans le terminal.</figcaption>
      </figure>
      <ul>
        <li>L'accueil crée un programme, un projet ou un site <Link href="/docs/atlas">Atlas</Link>.</li>
        <li>Un programme Feron s'exécute, se débogue et se vérifie sans rien régler : l'extension du langage est déjà là.</li>
        <li>« Voir le site Atlas à côté du code » montre le site pendant qu'on l'écrit.</li>
        <li>
          Le panneau Extensions cherche et installe depuis <a href="https://open-vsx.org">Open VSX</a> : langages, thèmes, Git, bases de
          données, assistants. Celui de Microsoft est réservé à ses propres produits ; la plupart des extensions connues sont sur les
          deux.
        </li>
      </ul>
      <figure className="capture">
        <img src="/ecran/ide-vscode-magasin.webp" width={1600} height={601} alt="Feron IDE : le panneau Extensions montre des thèmes d'Open VSX, à côté de l'accueil." />
        <figcaption>Le magasin d'extensions.</figcaption>
      </figure>
      <p>Windows et macOS demandent une confirmation à la première ouverture : les installateurs ne sont pas encore signés.</p>

      <h2>L'édition légère, en détail</h2>
      <p>
        Le terminal, les versions du projet, les menus, plusieurs curseurs et le renommage dans tout le projet arrivent avec la{" "}
        <Link href="/docs/version-0-8">0.8.0</Link>. Le repli des blocs, les branches et le renommage des membres, avec la{" "}
        <Link href="/docs/version-0-9">0.9.0</Link>. Les tailles à la souris et les projets récents, avec la{" "}
        <Link href="/docs/version-0-10">0.10.0</Link>. Les blocs repliés gardés d'une séance à l'autre, avec la{" "}
        <Link href="/docs/version-0-11">0.11.0</Link>. La suite proposée pendant la frappe, avec la{" "}
        <Link href="/docs/version-0-12">0.12.0</Link>. Le placement libre à la souris, avec la{" "}
        <Link href="/docs/version-0-13">0.13.0</Link>. Les thèmes et les extraits d'Open VSX, avec la{" "}
        <Link href="/docs/version-0-14">0.14.0</Link>.
      </p>
      <figure className="capture">
        <img src="/ecran/ide-versions.webp" width={1280} height={800} alt="Feron IDE : à gauche la liste des fichiers changés, à droite un programme avec une ligne retirée en rouge et deux lignes ajoutées en vert." />
        <figcaption>Les changements d'un fichier, comparés à la dernière version gardée.</figcaption>
      </figure>
      <ul>
        <li>
          <strong>Terminal</strong> : de vraies consoles, plusieurs à la fois. La commande <code>feron</code> y est toujours
          trouvée.
        </li>
        <li>
          <strong>Versions</strong> : les fichiers changés, la comparaison ligne à ligne, une version à garder, un retour en
          arrière. Cliquez sur le nom de la branche pour en changer ou en créer une. Git doit être installé.
        </li>
        <li>
          <strong>Plusieurs curseurs</strong> : Ctrl+Maj+D choisit aussi le même mot plus loin, Ctrl+Maj+M le choisit partout.
        </li>
        <li>
          <strong>Renommer</strong> : F2 change un nom dans tous les fichiers du projet, membres d'une classe compris. Dans le doute, rien n'est changé et la
          raison est donnée.
        </li>
        <li>
          <strong>Bibliothèques</strong> : le menu Lancer en installe une dans le projet.
        </li>
        <li>
          <strong>Replier</strong> : un clic dans la marge, ou Ctrl+Maj+K, cache le contenu d'un bloc.
        </li>
        <li>
          Les parenthèses ont une couleur par niveau, et le titre de la fonction en cours reste en haut.
        </li>
      </ul>

      <h2>L'ouvrir</h2>
      <p>
        Après l'installation, choisissez <strong>Feron IDE</strong> dans le menu Démarrer. Dans un terminal, donnez un dossier ou
        un fichier :
      </p>
      <Code langue="texte">{`feron ide mon-projet
feron ide essai.fe`}</Code>
      <p>
        Sans rien après, il rouvre le dernier dossier et ses onglets. S'il n'y en a pas, l'accueil propose d'ouvrir un dossier, de
        créer un projet ou d'en reprendre un récent. <strong>Fermer le dossier</strong>, dans le menu Fichier, y revient.
      </p>

      <h2>Se repérer</h2>
      <ul>
        <li>À gauche, les icônes montrent les fichiers, les éléments du dessin, la recherche, les versions, le plan du fichier, le débogueur et les extensions.</li>
        <li>En haut, les menus contiennent les commandes, et un champ trouve un fichier ; tapez <code>&gt;</code> pour chercher une commande.</li>
        <li>Au centre, le code, le dessin, ou les deux côte à côte. En bas, la sortie du programme et ses erreurs.</li>
        <li>Une icône dit son nom quand la souris s'y arrête. Tirez le bord d'un panneau pour changer sa taille.</li>
        <li>Quatre thèmes : sombre, papier, contraste et clair.</li>
      </ul>

      <h2>Installer des extensions</h2>
      <p>
        Une extension ajoute des commandes à l'IDE, ou un assistant avec qui parler. Ouvrez le panneau Extensions, à gauche, puis cliquez sur{" "}
        <strong>Installer</strong>. Trois sont livrées : Claude Code, Trier les lignes et Compter les mots.
      </p>
      <h3>Claude Code</h3>
      <ol>
        <li>Installez l'extension. Si Claude Code n'est pas sur l'ordinateur, l'IDE montre la commande qui l'installe et attend votre accord.</li>
        <li>La première fois, ouvrez-le dans un terminal, par le bouton du panneau, et connectez-vous avec votre compte Anthropic.</li>
        <li>
          La conversation s'ouvre à droite du code. Écrivez, puis Entrée. La réponse s'affiche à mesure, avec les fichiers lus ou
          changés ; un programme proposé se copie ou s'écrit dans votre fichier.
        </li>
        <li>
          Au départ, il ne fait que lire. Choisissez <strong>Modifier</strong> pour qu'il puisse changer, déplacer ou effacer
          vos fichiers sans demander à chaque fois.
        </li>
      </ol>
      <p className="note">
        <strong>Ce qui est envoyé.</strong> Vos questions et les fichiers que Claude Code lit partent chez Anthropic. Un changement
        demandé s'écrit directement dans vos fichiers. L'IDE montre ensuite chaque fichier changé : vous gardez ou vous annulez.
      </p>
      <h3>Compléter pendant la frappe</h3>
      <p>
        Marquez une pause en fin de ligne : l'assistant propose la suite, en gris. Tab l'accepte, Échap la refuse. Il est arrêté au
        départ : cliquez sur <strong>Compléter pendant la frappe</strong> dans le panneau Extensions, ou faites Ctrl+Maj+Espace.
        L'IDE dit alors ce qui est envoyé : à chaque pause, le texte autour du curseur, dans un programme Feron seulement. La{" "}
        <Link href="/docs/version-0-12">version 0.12 en détail</Link> l'explique.
      </p>
      <p>
        Vous pouvez aussi écrire la vôtre : un dossier, une description et un programme Feron. Le{" "}
        <a href="https://github.com/fwinflo2-maker/feron/blob/main/docs/EXTENSIONS_IDE.md">guide</a> donne le format.
      </p>

      <h2>Les touches utiles</h2>
      <Tableau
        titres={["Touches", "Effet"]}
        lignes={[
          ["F5", "Exécuter le programme"],
          ["F4", "Passer du code au dessin, puis aux deux"],
          ["F9, F10, F11", "Point d'arrêt, avancer d'une ligne, entrer dans une fonction"],
          ["F12", "Aller à la définition d'un nom"],
          ["F2", "Renommer dans tout le projet"],
          ["Ctrl+Maj+K", "Replier ou déplier un bloc"],
          ["Ctrl+Maj+D", "Choisir aussi le même mot plus loin"],
          ["Ctrl+Maj+J", "Montrer le terminal"],
          ["Ctrl+Maj+P", "Montrer toutes les commandes"],
          ["Ctrl+Maj+X", "Montrer les extensions"],
          ["Ctrl+Maj+L", "Parler avec l'assistant"],
          ["Ctrl+Maj+Espace", "Compléter pendant la frappe, ou arrêter"],
          ["Tab, Échap", "Accepter ou refuser la suite proposée"],
        ]}
      />

      <h2>Limites de l'édition légère</h2>
      <ul>
        <li>Windows seulement.</li>
        <li>Réunir deux branches Git, ou en supprimer une, se fait dans le terminal.</li>
        <li>La suite proposée pendant la frappe demande un compte Anthropic et peut prendre quelques secondes.</li>
        <li>Les extensions de VS Code ne fonctionnent pas ici. Sans l'extension Claude Code, l'IDE n'envoie rien.</li>
        <li>Le dessin ne lit pas les boucles, les conditions ni les fonctions qu'une vue appelle. Il le dit, et garde le code.</li>
        <li>Les actions du dessin changent des valeurs. Cacher un élément ou ouvrir une autre fenêtre s'écrit dans le code.</li>
        <li>Un membre ne se renomme pas si la classe d'un objet reste incertaine : l'IDE donne la ligne.</li>
        <li>Un fichier de plus de 2 Mo, ou qui n'est pas en UTF-8, n'est pas ouvert.</li>
      </ul>
    </>
  );
}
