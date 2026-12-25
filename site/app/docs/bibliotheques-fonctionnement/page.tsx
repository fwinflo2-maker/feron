import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Commande } from "@/components/Commande";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Bibliothèques : comment ça marche",
  description: "D'où viennent les bibliothèques, ce que fait feron installer, trouver un nom, partager un projet et comprendre un échec.",
};

export default function CommentCaMarche() {
  return (
    <>
      <h1>Bibliothèques : comment ça marche</h1>
      <p className="chapo">Pour les curieux, pour ceux qui viennent de Python, et pour comprendre une installation qui échoue.</p>
      <p>
        Pour choisir une bibliothèque et l'employer, la page{" "}
        <Link href="/docs/bibliotheques-approuvees">Bibliothèques pour Feron</Link> suffit. Pour suivre un exemple complet, lisez{" "}
        <Link href="/docs/bibliotheques-pas-a-pas">Une bibliothèque, pas à pas</Link>.
      </p>
      <p className="note">
        <code>feron installer</code> est dans la version à télécharger. Les commandes <code>désinstaller</code>,{" "}
        <code>lister</code>, <code>actualiser</code>, <code>pip</code> et <code>aide</code> arrivent avec la{" "}
        <Link href="/docs/version-0-7">0.7.0, en préparation</Link>.
      </p>

      <h2>D'où viennent les bibliothèques</h2>
      <p>
        Feron a son propre interpréteur et ses propres modules. Il sait aussi employer les bibliothèques de Python, sans les
        modifier. Elles appartiennent à leurs auteurs, qui les publient sur <a href="https://pypi.org">pypi.org</a>.
      </p>

      <h2>Ce que fait feron installer</h2>
      <ol>
        <li>
          Feron cherche un Python : celui que désigne <code>FERON_PYTHON</code>, sinon celui qui est fourni avec Feron, sinon
          celui de l'ordinateur.
        </li>
        <li>
          La première fois, il crée le dossier <code>.venv</code> : un Python propre au projet. Les bibliothèques y sont
          rangées, sans toucher au reste de l'ordinateur.
        </li>
        <li>
          Il lance pip, l'outil d'installation de Python. pip télécharge la bibliothèque depuis pypi.org, avec celles dont elle a
          besoin.
        </li>
        <li>
          Si tout s'est bien passé, il note son nom dans <code>dependances.txt</code>.
        </li>
        <li>
          À l'exécution, <code>importer</code> charge la bibliothèque dans le vrai Python du projet. PyO3, une bibliothèque Rust,
          fait le lien entre les deux langages.
        </li>
      </ol>
      <p>Vous n'avez pas à activer d'environnement : Feron trouve celui du projet.</p>

      <h2>Trouver le bon nom</h2>
      <ol>
        <li>
          Cherchez la bibliothèque sur <a href="https://pypi.org">pypi.org</a> et ouvrez sa page.
        </li>
        <li>
          En haut, la page montre une ligne comme <code>pip install python-can</code>. Le nom à installer est celui qui suit{" "}
          <code>install</code>.
        </li>
        <li>
          Lisez la description. Elle dit à quoi sert la bibliothèque et montre d'habitude la ligne <code>import</code>, qui
          donne le nom à importer.
        </li>
      </ol>
      <p>
        N'importe qui peut publier sur pypi.org, et des noms se ressemblent. Une bibliothèque a les mêmes droits que votre
        programme : vérifiez son nom et son auteur avant de l'installer.
      </p>

      <h3>Deux noms pour une bibliothèque</h3>
      <p>Le nom à importer est parfois différent du nom à installer.</p>
      <Tableau
        titres={["À installer", "À importer", "Pour"]}
        lignes={[
          ["`feron installer pillow`", "`importer PIL`", "Les images"],
          ["`feron installer scikit-learn`", "`importer sklearn`", "L'apprentissage automatique"],
          ["`feron installer beautifulsoup4`", "`importer bs4`", "Les pages web"],
          ["`feron installer opencv-python`", "`importer cv2`", "La vision par ordinateur"],
          ["`feron installer pyyaml`", "`importer yaml`", "Les fichiers YAML"],
          ["`feron installer python-docx`", "`importer docx`", "Les documents Word"],
          ["`feron installer python-dateutil`", "`importer dateutil`", "Les dates"],
          ["`feron installer pyserial`", "`importer serial`", "Les ports série"],
          ["`feron installer python-can`", "`importer can`", "Le bus CAN"],
        ]}
      />
      <p>
        À partir de la 0.7.0, Feron connaît 25 de ces noms. Après l'installation, il rappelle le nom à importer. Si le module
        manque, l'erreur propose la bonne commande. Pour les autres, la page de pypi.org fait foi.
      </p>

      <h3>L'exemple du bus CAN</h3>
      <p>
        Pour parler à un bus CAN, comme celui d'une voiture, il faut <code>python-can</code>. Sur pypi.org, <code>can</code>{" "}
        tout court est une autre bibliothèque, sans rapport avec le bus. Elle s'installerait sans erreur, et le programme ne
        marcherait pas.
      </p>
      <Commande>feron installer python-can</Commande>
      <Code>{"importer can"}</Code>

      <h2>Plusieurs à la fois, ou une version précise</h2>
      <Commande>{`feron installer flask requests
feron installer "flask==3.0"
feron installer "flask>=3.0"`}</Commande>
      <p>
        Gardez les guillemets : sans eux, le terminal comprend <code>&gt;</code> autrement. La version demandée est notée dans{" "}
        <code>dependances.txt</code>.
      </p>

      <h2>Voir, mettre à jour, retirer</h2>
      <p>À partir de la 0.7.0, en préparation :</p>
      <Tableau
        titres={["Commande", "Effet"]}
        lignes={[
          ["`feron lister`", "Montre les bibliothèques du projet et leur version, puis celles qui sont venues avec elles"],
          ["`feron actualiser flask`", "Prend la dernière version de Flask"],
          ["`feron actualiser`", "Met à jour toutes celles de `dependances.txt`, sauf si une version précise y est écrite"],
          ["`feron désinstaller flask`", "Retire Flask du projet et de `dependances.txt`. Les bibliothèques venues avec elle restent"],
          ["`feron pip show flask`", "Transmet la suite à pip, dans l'environnement du projet"],
          ["`feron aide installer`", "Explique une commande, avec des exemples"],
        ]}
      />
      <p>
        Si une version précise de Flask est écrite dans <code>dependances.txt</code>, <code>feron actualiser flask</code> ne change
        pas cette ligne. Corrigez-la à la main.
      </p>
      <p>
        <code>feron pip install flask</code> installe aussi, mais ne note rien dans <code>dependances.txt</code>. Préférez{" "}
        <code>feron installer flask</code>.
      </p>

      <h2>Partager le projet</h2>
      <p>
        Donnez vos programmes et <code>dependances.txt</code>, mais pas <code>.venv</code> : ce dossier est lourd et propre à
        votre ordinateur. La personne qui reçoit le projet installe tout ce qu'il énumère avec une commande :
      </p>
      <Commande>feron installer</Commande>
      <p>
        Sans version écrite, elle reçoit la plus récente, qui peut différer de la vôtre. Pour l'éviter, notez une version précise.
      </p>
      <p>
        Un projet Python a souvent un fichier <code>requirements.txt</code>. Recopiez ses lignes dans <code>dependances.txt</code>
        {" "}: le format est le même.
      </p>

      <h2>Pour ceux qui viennent de Python</h2>
      <Tableau
        titres={["Avec Python", "Avec Feron"]}
        lignes={[
          ["`python -m venv .venv`", "Rien à faire : la première installation s'en charge"],
          ["`pip install flask`", "`feron installer flask`"],
          ["`pip install -r requirements.txt`", "`feron installer`, qui lit `dependances.txt`"],
          ["`pip install --upgrade flask`", "`feron actualiser flask` (0.7.0)"],
          ["`pip uninstall flask`", "`feron désinstaller flask` (0.7.0)"],
          ["`pip list`", "`feron lister` (0.7.0)"],
          ["`pip show flask`", "`feron pip show flask` (0.7.0)"],
          ["`import flask`", "`importer flask`"],
          ["`python programme.py`", "`feron programme.fe`"],
        ]}
      />
      <p>
        La commande s'écrit <code>feron installer</code>, en français. À partir de la 0.7.0, <code>feron install</code>{" "}
        n'installe rien et rappelle la bonne écriture.
      </p>

      <h2>Quand l'installation échoue</h2>
      <p>
        Les lignes de pip s'affichent au-dessus du message de Feron. Elles sont en anglais. La cause est souvent dans les
        dernières.
      </p>
      <Tableau
        titres={["Ce que vous voyez", "Ce qu'il faut faire"]}
        lignes={[
          ["`No matching distribution found`", "Le nom est mal écrit, ou la bibliothèque n'existe pas pour votre version de Python ou votre système. Sa page sur pypi.org le dit"],
          ["Une erreur de connexion", "Vérifiez le réseau, puis relancez la commande"],
          ["Une erreur de compilation", "Aucun fichier tout prêt n'existe pour votre ordinateur. Lisez la page de la bibliothèque : elle dit quoi installer en plus"],
          ["« Python est introuvable »", "Installez Python 3.9 ou plus récent. Les versions de Feron à télécharger le contiennent déjà"],
          ["L'environnement n'a pas pu être créé, sous Debian ou Ubuntu", "Installez le paquet `python3-venv`"],
          ["L'installation réussit, mais le module est introuvable", "Le nom à importer est différent, ou le programme n'est pas dans le dossier du projet"],
        ]}
      />
      <p>
        Pour voir quel Python est employé, tapez <code>feron python</code>. Pour examiner toute l'installation, tapez{" "}
        <code>feron diagnostic</code>.
      </p>

      <h2>Les limites</h2>
      <ul>
        <li>
          Une bibliothèque peut manquer pour une version de Python ou pour un système. Feron ne peut pas l'ajouter : cela dépend de
          ses auteurs.
        </li>
        <li>
          Notre essai automatique ne porte que sur celles de la page{" "}
          <Link href="/docs/bibliotheques-approuvees">Bibliothèques pour Feron</Link>.
        </li>
        <li>Les messages de pip et la documentation des bibliothèques sont le plus souvent en anglais.</li>
        <li>L'installation demande une connexion à internet. Le programme, ensuite, n'en a besoin que s'il s'en sert.</li>
        <li>La console de ce site n'a pas Python : ces exemples s'exécutent sur votre ordinateur.</li>
      </ul>
      <p>
        Les conversions entre les deux langages ont aussi leurs règles : voir{" "}
        <Link href="/docs/python-echanges">Échanges et limites</Link>.
      </p>

      <h2>installer ou paquet</h2>
      <Tableau
        titres={["", "`feron installer`", "`feron paquet`"]}
        lignes={[
          ["Pour", "Les bibliothèques Python", "Les paquets écrits en Feron"],
          ["Ils viennent", "De pypi.org", "D'un dossier ou d'un dépôt Git"],
          ["Leur liste", "`dependances.txt`", "`paquets.txt`"],
          ["Python", "Nécessaire", "Inutile, sauf si le paquet s'en sert"],
        ]}
      />
      <p>
        <code>feron installer</code>, sans nom, installe les deux listes. Les paquets Feron n'ont pas encore de catalogue : voir{" "}
        <Link href="/docs/paquets">Partager un paquet Feron</Link>.
      </p>
      <p>
        La suite : <Link href="/docs/python">Utiliser une bibliothèque</Link> dans un programme, ou{" "}
        <Link href="/docs/depuis-python">Venir de Python</Link>.
      </p>
    </>
  );
}
