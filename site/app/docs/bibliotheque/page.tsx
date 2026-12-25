import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Essai } from "@/components/Console";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Modules fournis avec Feron",
  description: "Fichiers, JSON, CSV, dates, ensembles, hasard et maths : les modules de Feron, qui fonctionnent sans Python.",
};

const TITRES = ["Écriture", "Effet"];

const FICHIERS = [
  ["`lire(chemin)`, `lignes(chemin)`", "Donne le texte, ou la liste des lignes"],
  ["`écrire(chemin, texte)`", "Écrit le fichier ; l'ancien contenu est remplacé"],
  ["`ajouter(chemin, texte)`", "Écrit à la fin"],
  ["`existe(chemin)`, `est_dossier(chemin)`, `taille(chemin)`", "Renseigne sur un chemin ; la taille est en octets"],
  ["`lister(dossier)`, `créer_dossier(chemin)`", "Donne les noms qu'il contient, ou le crée"],
  ["`copier(a, b)`, `renommer(a, b)`", "Refuse si `b` existe déjà"],
  ["`effacer(chemin)`", "Efface un fichier, ou un dossier vide"],
];

const DATES = [
  ["`Date(année, mois, jour)`, `lire(\"22/12/2026\")`", "Crée une date ; `lire` accepte aussi `\"2026-12-22\"`"],
  ["`aujourd_hui()`, `heure()`", "Donne la date et l'heure de l'ordinateur"],
  ["`date + 7`, `date - 7`, `fin - début`", "Avance, recule, ou compte les jours entre deux dates"],
  ["`date.plus_mois(1)`", "Le 31 janvier donne le dernier jour de février"],
  ["`date.en_lettres()`, `date.en_chiffres()`", "« mardi 22 décembre 2026 », « 22/12/2026 »"],
  ["`date.année`, `date.mois`, `date.jour`, `date.jour_semaine`", "Donne une partie de la date"],
  ["`maintenant()`, `lire_moment(\"2026-12-23 22:30\")`", "Donne une date avec son heure, sans fuseau horaire"],
  ["`maintenant_dans(\"Africa/Douala\")`", "L'heure qu'il est dans un fuseau"],
  ["`vers_fuseau(universel, fuseau)`, `depuis_fuseau(local, fuseau)`", "Passe de l'heure universelle à l'heure d'un pays, et retour"],
  ["`secondes()`", "Sert à mesurer une durée"],
];

const HASARD = [
  ["`nombre(1, 6)`", "Un entier, bornes comprises"],
  ["`fraction()`", "Un décimal entre 0 et 1"],
  ["`choisir(liste)`, `tirer(liste, 3)`", "Un élément, ou plusieurs sans répétition"],
  ["`mélanger(liste)`", "Une nouvelle liste, dans un autre ordre"],
  ["`graine(7)`", "Redonne chaque fois la même suite"],
];

const MATHS = [
  ["`pi`, `e`", "Les deux constantes"],
  ["`racine`, `exponentielle`, `logarithme(x, base)`", "Racine carrée, exponentielle, logarithme"],
  ["`sinus`, `cosinus`, `tangente`", "Angles en radians"],
  ["`plancher`, `plafond`", "Entier juste en dessous, ou juste au-dessus"],
  ["`pgcd`, `factorielle`", "Calculs sur les entiers"],
  ["`moyenne`, `médiane`, `écart_type`", "Résumé d'une liste ; l'écart type est celui d'une population entière"],
];

export default function Bibliotheque() {
  return (
    <>
      <h1>Modules fournis avec Feron</h1>
      <p className="chapo">Des modules en français, compris dans Feron. Ils fonctionnent sans Python.</p>

      <h2>dates</h2>
      <p>
        Pour les heures de plusieurs pays : <Link href="/docs/dates">dates et fuseaux horaires</Link>.
      </p>
      <Essai>{`importer dates

début = dates.Date(2026, 9, 7)
fin = dates.lire("18/12/2026")

afficher("Du", début.en_lettres())
afficher("au", fin.en_lettres())
afficher("Durée :", fin - début, "jours")
afficher("Rappel :", (fin - 7).en_chiffres())`}</Essai>
      <Tableau titres={TITRES} lignes={DATES} />

      <h2>données</h2>
      <p>Ce module lit et écrit deux formats courants : JSON et CSV, celui des tableurs.</p>
      <Essai>{`importer données

ventes = données.lire_csv("produit;prix\\npain;150\\nlait;600", séparateur=";")
pour vente dans ventes:
    vente["prix"] = entier(vente["prix"])

afficher("Total :", somme([v["prix"] pour v dans ventes]))
afficher(données.écrire_json(ventes, retrait=2))`}</Essai>
      <p>
        <code>lire_json</code> et <code>lire_csv</code> reçoivent un texte, <code>écrire_json</code> et{" "}
        <code>écrire_csv</code> en donnent un. Chaque ligne d'un CSV devient un dictionnaire, et ses valeurs sont des
        textes : convertissez les nombres.
      </p>

      <h2>hasard</h2>
      <Essai>{`importer hasard

équipe = ["Awa", "Boris", "Chloé", "Koffi"]
afficher("Dé :", hasard.nombre(1, 6))
afficher("Au tableau :", hasard.choisir(équipe))
afficher("Ordre de passage :", hasard.mélanger(équipe))`}</Essai>
      <Tableau titres={TITRES} lignes={HASARD} />
      <p>Ce hasard convient à un jeu ou à un tirage, pas à la création d'un mot de passe.</p>

      <h2>maths</h2>
      <Essai>{`importer maths

notes = [12, 15, 9, 18, 14]
afficher("Moyenne :", maths.moyenne(notes))
afficher("Médiane :", maths.médiane(notes))
afficher("Écart type :", arrondir(maths.écart_type(notes), 2))
afficher("Hypoténuse :", maths.racine(3 ** 2 + 4 ** 2))`}</Essai>
      <Tableau titres={TITRES} lignes={MATHS} />

      <h2>fichiers</h2>
      <p>Le navigateur ne donne pas accès à vos fichiers : celui-ci s'emploie seulement sur un ordinateur.</p>
      <Code titre="courses.feron">{`importer fichiers

fichiers.écrire("courses.txt", "pain\\nlait\\n")
fichiers.ajouter("courses.txt", "riz\\n")

pour article dans fichiers.lignes("courses.txt"):
    afficher("-", article)`}</Code>
      <Code langue="texte" titre="feron courses.feron">{`- pain
- lait
- riz`}</Code>
      <Tableau titres={TITRES} lignes={FICHIERS} />
      <p>
        Les textes sont en UTF-8. Pour une image, <code>lire_octets</code> et <code>écrire_octets</code> donnent le
        contenu brut, par morceaux si besoin.
      </p>

      <h2>chemins, ensembles et textes</h2>
      <Essai>{`importer chemins, ensembles, textes

afficher(chemins.joindre("photos", "2026", "mer.jpg"))
afficher(chemins.extension("photos/mer.jpg"))
afficher(trier(["zèbre", "école", "facile"], clé=textes.clé_de_tri))

lundi = ensembles.en_ensemble(["Awa", "Boris"])
mardi = ensembles.en_ensemble(["Boris", "Chloé"])
afficher("Les deux jours :", trier(lundi.commun(mardi)))`}</Essai>

      <h2>réseau</h2>
      <p>
        <Link href="/docs/reseau">La page du réseau</Link> montre un client et un serveur.
      </p>
      <p>
        Interroger un service web, télécharger un fichier ou servir une page, sans démarrer Python. Le module est
        expérimental ; HTTPS est essayé sous Windows, Linux et macOS.
      </p>
      <Code titre="reponse.fe">{`importer réseau

réponse = réseau.obtenir("https://example.com")
afficher(réponse.code)
réseau.télécharger("https://example.com", "page.html")`}</Code>

      <h2>parallèle</h2>
      <p>
        Voir <Link href="/docs/parallele">Calculer sur plusieurs cœurs</Link>.
      </p>
      <p>
        <code>ensemble</code> lance plusieurs calculs sur plusieurs cœurs, et rend leurs résultats dans l'ordre. Chaque tâche
        travaille sur une copie de ses données et n'emploie pas Python. Expérimental.
      </p>
      <Code titre="deux-calculs.fe">{`importer parallèle

fonction somme(début, fin):
    total = 0
    pour n dans intervalle(début, fin):
        total += n
    renvoyer total

afficher(parallèle.ensemble(
    fonction(): somme(0, 500000),
    fonction(): somme(500000, 1000000),
))`}</Code>

      <h2>Les autres modules</h2>
      <ul>
        <li>
          <code>motifs</code> cherche dans un texte avec une expression régulière.
        </li>
        <li>
          <code>programme</code> donne les arguments et les variables d'environnement.
        </li>
        <li>
          <code>attentes</code> sert à écrire des tests, lancés par <code>feron tester</code>.
        </li>
        <li>
          <code>métier</code>, <code>cobol</code> et <code>écran</code> sont expérimentaux : voir <Link href="/docs/metier">Feron Métier</Link> et
          <Link href="/docs/feron-ui">Feron UI</Link>.
        </li>
      </ul>

      <h2>Un fichier du même nom</h2>
      <p>
        Si votre dossier contient <code>dates.feron</code>, c'est lui qui est importé. L'ordre complet est dans{" "}
        <Link href="/docs/modules">Modules et paquets</Link>.
      </p>
    </>
  );
}
