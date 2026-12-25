import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Fichiers COBOL",
  description: "Lire et écrire avec Feron les fichiers d'un programme COBOL à partir de sa description : EBCDIC, COMP-3 et nombres exacts.",
};

export default function Cobol() {
  return (
    <>
      <h1>Fichiers COBOL</h1>
      <p className="chapo">Lire et écrire les fichiers d'un programme COBOL à partir de sa description (copybook).</p>
      <p className="note">
        Module expérimental, depuis la 0.6.0. Il n'a pas encore été essayé sur un fichier venu d'un vrai ordinateur IBM :
        comparez ses résultats avec ceux du programme d'origine.
      </p>
      <Code titre="clients.fe">{`importer cobol

client = cobol.Enregistrement("""
       01  CLIENT.
           05  CODE-CLIENT   PIC X(6).
           05  SOLDE         PIC S9(5)V99 COMP-3.
""", "cp1147")

octets = client.écrire({"CODE-CLIENT": "RIZ", "SOLDE": exact("-12.50")})
afficher(client.largeur, octets)
afficher(client.lire(octets))

client.écrire_fichier("clients.dat", [
    {"CODE-CLIENT": "RIZ", "SOLDE": exact("-12.50")},
    {"CODE-CLIENT": "MIL", "SOLDE": exact("300.00")},
])
afficher(somme([c["SOLDE"] pour c dans client.lire_fichier("clients.dat")]))`}</Code>
      <Code langue="texte" titre="feron clients.fe">{`10 [217, 201, 233, 64, 64, 64, 0, 1, 37, 13]
{"CODE-CLIENT": "RIZ", "SOLDE": -12.50}
287.50`}</Code>

      <h2>À quoi ça sert</h2>
      <p>
        Beaucoup de données de gestion sortent encore d'un programme COBOL, dans des fichiers sans séparateur : chaque
        rubrique occupe une place fixe. La description, ou <em>copybook</em>, donne ces places. Feron la lit telle quelle et
        rend des dictionnaires, avec des montants exacts.
      </p>
      <Tableau
        titres={["Dans la description", "Ce que Feron donne"]}
        lignes={[
          ["`PIC X(6)`", "Un texte, sans les espaces de fin"],
          ["`PIC S9(5)V99 COMP-3`", "Un nombre exact : deux chiffres par octet, le signe à la fin"],
          ["`V`", "La place de la virgule, qui n'est pas écrite dans le fichier"],
        ]}
      />

      <h2>La page de codes</h2>
      <p>
        C'est à la personne qui fournit le fichier de la donner : <code>cp297</code> ou <code>cp1147</code> pour un
        ordinateur IBM français, <code>cp037</code> ou <code>cp500</code> ailleurs, <code>cp1252</code> pour un COBOL sur
        PC. Transférez le fichier en binaire : une conversion de texte détruit les nombres COMP-3.
      </p>

      <h2>Ce qui est lu</h2>
      <ul>
        <li>
          <code>PIC X</code>, <code>9</code>, <code>S</code> et <code>V</code> ; <code>DISPLAY</code>, <code>COMP-3</code>,{" "}
          <code>COMP</code> ; <code>OCCURS</code> fixe et les groupes.
        </li>
        <li>
          <code>REDEFINES</code>, depuis la <Link href="/docs/version-0-8">0.8.0</Link> : une même place se lit de plusieurs
          façons. Vous dites laquelle avec <code>vues</code>.
        </li>
        <li>
          Refusés dès la description : <code>OCCURS DEPENDING</code>, <code>COMP-1</code> et{" "}
          <code>COMP-2</code>.
        </li>
        <li>Un chiffre abîmé est une erreur qui nomme l'enregistrement et la rubrique : Feron ne devine pas.</li>
      </ul>
      <h2>Les erreurs fréquentes</h2>
      <ul>
        <li>
          Se tromper de page de codes. Entre deux pages IBM, les lettres sans accent restent justes et les accents changent :
          vérifiez une ligne qui en contient.
        </li>
        <li>Recevoir un fichier déjà converti en texte : redemandez-le en binaire.</li>
      </ul>
      <p>
        Pour les calculs, les ruptures et les tris, voir <Link href="/docs/metier">Feron Métier</Link>. La page{" "}
        <Link href="/docs/comparaison">Feron et les autres langages</Link> dit ce que COBOL fait déjà pour l'argent.
      </p>
    </>
  );
}
