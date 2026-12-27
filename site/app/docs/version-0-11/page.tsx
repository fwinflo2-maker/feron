import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";

export const metadata: Metadata = {
  title: "La version 0.11 en détail",
  description: "Les membres d'un objet proposés pendant la frappe, des paquets qui se mettent à jour et un service réseau pour plusieurs clients.",
};

export default function Version011() {
  return (
    <>
      <h1>La version 0.11 en détail</h1>
      <p className="chapo">Des outils plus complets autour du même langage.</p>
      <p>
        Elle se trouve à la page <Link href="/telecharger">Télécharger</Link>. Les programmes de la 0.10.0 marchent sans
        changement.
      </p>

      <h2>La complétion connaît vos classes</h2>
      <Code>{`classe Livre:
    constructeur(soi, titre):
        soi.titre = titre

    fonction décrire(soi):
        renvoyer f"Livre : {soi.titre}"

livre = Livre("Atlas")
afficher(livre.décrire())`}</Code>
      <p>
        Après <code>livre.</code>, VS Code et Feron IDE proposent <code>titre</code> et <code>décrire</code>, avec ce que la
        classe reçoit de ses parents. Un membre privé n'est proposé que dans sa classe. Si l'éditeur ne peut pas savoir de
        quelle classe est l'objet, il propose les méthodes qu'il connaît.
      </p>
      <p>
        Dans Feron IDE, les accents sont facultatifs : <code>enumer</code> propose <code>énumérer</code>.
      </p>

      <h2>Mettre à jour ses paquets</h2>
      <Code langue="texte">{`feron paquet actualiser
feron paquet actualiser validation`}</Code>
      <p>
        Feron montre l'ancienne et la nouvelle version. Sans cette commande, un paquet ne change jamais tout seul. Voir{" "}
        <Link href="/docs/paquets">Partager un paquet Feron</Link>.
      </p>

      <h2>Plusieurs clients pour un service</h2>
      <p>
        <code>réseau.servir</code> reçoit plusieurs clients à la fois : un client lent ne fait plus attendre les autres. Votre
        fonction traite toujours une demande après l'autre. Voir <Link href="/docs/reseau">Le réseau</Link>.
      </p>

      <h2>Les éditeurs</h2>
      <ul>
        <li>
          <Link href="/docs/ide">Feron IDE</Link> retrouve les blocs repliés de la séance précédente.
        </li>
        <li>Le débogueur est essayé sur trois applications en plusieurs fichiers, à chaque changement de Feron.</li>
        <li>L'extension VS Code est essayée sous Windows, Linux et macOS.</li>
      </ul>
      <p>
        La version précédente : <Link href="/docs/version-0-10">la 0.10 en détail</Link>.
      </p>
    </>
  );
}
