import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Essai } from "@/components/Console";
import { DEPOT } from "@/lib/site";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Feron Métier, gestion et COBOL",
  description: "Argent exact, enregistrements de largeur fixe et traitements par lots : les usages de COBOL, en Feron.",
};

export default function Metier() {
  return (
    <>
      <h1>Feron Métier</h1>
      <p className="chapo">
        L'argent au centime près, les lignes de largeur fixe, les gros fichiers traités par lots : ce qu'on demande d'habitude à
        COBOL, écrit en français.
      </p>
      <p className="note">
        <strong>Expérimental</strong>, depuis la version 0.5.0. Feron lit les fichiers d'un programme COBOL, mais n'exécute pas
        ce programme. Il n'est pas certifié pour la banque.
      </p>

      <h2>Des nombres exacts</h2>
      <p>
        <code>exact</code> compte comme sur le papier, avec 38 chiffres au plus. Un calcul donne le résultat juste ou une erreur,
        jamais un arrondi caché.
      </p>
      <Essai>{`afficher(0.1 + 0.2 == 0.3)
afficher(exact("0.1") + exact("0.2") == exact("0.3"))
afficher(exact("19.99") * 3)`}</Essai>

      <h2>Partager, arrondir, convertir</h2>
      <p>
        <code>répartir</code> ne perd aucun centime. <code>diviser</code> demande combien de décimales garder ; à
        partir de la 0.7.0, en préparation, elle s'emploie sans import.{" "}
        <code>Montant</code> refuse d'ajouter deux monnaies différentes. Le taux de change, lui, est à fournir.
      </p>
      <Essai>{`depuis métier importer Montant, diviser, répartir

afficher(répartir(100, [1, 1, 1]))
afficher(diviser(10, 3, 2))
total = Montant("19.99", "EUR") * 3
afficher(total)
afficher(total.converti("655.957", "XAF", 0))`}</Essai>

      <h2>Des lignes de largeur fixe</h2>
      <p>
        Un <code>Format</code> joue le rôle de la description d'un enregistrement COBOL. Il écrit la ligne et la relit. Une
        valeur trop grande est refusée, pas coupée.
      </p>
      <Essai>{`depuis métier importer Format, zone_nombre, zone_texte

article = Format([
    zone_texte("code", 6),
    zone_nombre("prix", 7, 2),
])
ligne = article.écrire({"code": "RIZ", "prix": exact("12.5")})
afficher(f"[{ligne}]")
afficher(article.lire(ligne))`}</Essai>

      <h2>Des sous-totaux</h2>
      <p>
        <code>ruptures</code> regroupe les éléments voisins qui ont la même clé. Triez-les d'abord.
      </p>
      <Essai>{`depuis métier importer ruptures

ventes = [("Douala", 1200), ("Douala", 800), ("Yaoundé", 950)]
pour chaque ville, lignes dans ruptures(ventes, fonction(v): v[0]):
    afficher(ville, somme([v[1] pour v dans lignes]))`}</Essai>

      <h2>De gros fichiers</h2>
      <p>
        <code>traiter</code> lit un fichier par lots et peut reprendre après un arrêt. <code>trier_fichier</code> trie un fichier
        plus grand que la mémoire. Après un arrêt, le lot interrompu peut être refait : votre programme doit le supporter.
      </p>
      <Code>{`depuis métier importer traiter, trier_fichier

fonction compter(lignes, premier):
    afficher(longueur(lignes), "lignes lues")

trier_fichier("ventes.txt", "triees.txt", fonction(l): l[0:6])
traiter("triees.txt", compter, reprise="ventes.reprise", taille=5000)`}</Code>

      <h2>Lire un fichier COBOL</h2>
      <p>
        Depuis la 0.6.0, le module <code>cobol</code> part de la description du programme d'origine, copiée telle quelle. Il
        connaît les textes EBCDIC, le COMP-3 et le binaire.
      </p>
      <Essai>{`importer cobol

client = cobol.Enregistrement("""
       01  CLIENT.
           05  CODE-CLIENT   PIC X(6).
           05  SOLDE         PIC S9(5)V99 COMP-3.
""", "cp1147")

octets = client.écrire({"CODE-CLIENT": "RIZ", "SOLDE": exact("-12.50")})
afficher(client.largeur, octets)
afficher(client.lire(octets))`}</Essai>
      <p>
        <code>lire_fichier</code> lit un fichier entier, <code>traiter</code> le lit par lots. Le fichier doit avoir été copié en
        binaire : une conversion de texte détruit les nombres.
      </p>
      <p className="note">Aucun fichier venu d'un vrai ordinateur IBM n'a encore été essayé. Comparez les premiers résultats.</p>

      <h2>Venir de COBOL</h2>
      <Tableau
        titres={["Besoin", "COBOL", "Feron"]}
        lignes={[
          ["Un montant exact", "`PIC 9(10)V99`", "`exact(\"12.50\")`"],
          ["Un enregistrement", "Niveaux `01`, `05`", "`Format`, `zone_texte`, `zone_nombre`"],
          ["Un groupe répété", "`OCCURS`", "`zone_groupe`"],
          ["Une division arrondie", "`DIVIDE … ROUNDED`", "`diviser(a, b, 2)`"],
          ["Un dépassement", "`ON SIZE ERROR`", "Toujours une erreur"],
          ["Trier un fichier", "`SORT`", "`trier_fichier`"],
        ]}
      />

      <h2>Limites</h2>
      <ul>
        <li>
          Pas de fichiers indexés. <code>REDEFINES</code> et <code>OCCURS … DEPENDING</code> sont refusés, avec un message.
        </li>
        <li>Pas d'états imprimables ni de piste d'audit.</li>
        <li>Lire et écrire des lignes fixes est de trois à neuf fois plus lent que le même travail en Python.</li>
        <li>Aucune mesure face à COBOL n'a été faite.</li>
      </ul>
      <p>
        Un exemple complet, avec journal et balance :{" "}
        <a href={`${DEPOT}/tree/main/applications/comptabilite`}>l'application de comptabilité</a>. Tous les détails sont dans{" "}
        <a href={`${DEPOT}/blob/main/docs/METIER.md`}>le document du dépôt</a>. Voir aussi{" "}
        <Link href="/docs/bibliotheque">les modules fournis</Link>.
      </p>
    </>
  );
}
