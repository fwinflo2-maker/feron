import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Essai } from "@/components/Console";
import apercu from "@/contenu/apercu.json";
import linux from "@/public/mesures/piliers/ubuntu-latest.json";
import windows from "@/public/mesures/piliers/windows-latest.json";
import { DEPOT } from "@/lib/site";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Expliquer, suivre, annuler",
  description:
    "pourquoi explique et justifie une valeur, toujours garde une formule à jour, tout ou rien annule une opération ratée, base de données comprise.",
};

type Releve = Record<string, Record<string, number | undefined>>;
const ms = (n?: number) => (n === undefined ? "" : `${Math.round(n).toLocaleString("fr-FR")} ms`);

function Mesures({ releve, colonnes }: { releve: Releve; colonnes: [string, string][] }) {
  const lignes = Object.entries(releve).filter(([, r]) => colonnes.every(([cle]) => r[cle] !== undefined));
  return <Tableau titres={["Programme", ...colonnes.map(([, titre]) => titre)]} lignes={lignes.map(([nom, r]) => [nom, ...colonnes.map(([cle]) => ms(r[cle]))])} />;
}

export default function Pourquoi() {
  return (
    <>
      <h1>Expliquer, suivre, annuler</h1>
      <p className="chapo">
        Trois instructions au cœur de Feron : <code>pourquoi</code> justifie un résultat, <code>toujours</code> tient une formule à
        jour, <code>tout ou rien</code> annule ce qui échoue.
      </p>
      <p>
        Un programme de gestion est souvent interrogé : pourquoi ce montant, pourquoi ce stock ? Il doit aussi rester juste quand une
        donnée change, et ne pas s'arrêter au milieu d'une opération.
      </p>

      <h2>
        <code>pourquoi</code> : d'où vient cette valeur
      </h2>
      <Essai>{apercu.pourquoi.code}</Essai>
      <p>
        L'explication vient de ce qui s'est vraiment passé : chaque affectation, chaque condition, avec sa ligne. On peut interroger une
        variable, un attribut ou un élément. <code>pourquoi total comme raison</code> range la réponse dans une variable.
      </p>

      <h3>Donner une raison</h3>
      <p>
        <code>parce que</code> rattache à une valeur ce que le calcul ne dit pas. <code>en clair</code> répond à la personne concernée.
      </p>
      <Essai>{`base = 300000 parce que {"motif": "contrat du 3 janvier", "unité": "FCFA"}
prime = 50000 parce que {"motif": "prime de rendement", "règle": "accord, article 12"}
avance = 30000 parce que {"motif": "avance sur salaire", "auteur": "Awa Koné"}
absence = 10000
net = base + prime - avance - absence

pourquoi net en clair`}</Essai>
      <p>
        Feron n'invente jamais une justification : ici, l'absence n'en a pas, et il le dit. Après <code>parce que</code> vient un texte,
        ou un dictionnaire dont les clés sont <code>motif</code>, <code>règle</code>, <code>source</code>, <code>référence</code>,{" "}
        <code>auteur</code>, <code>date</code>, <code>début</code>, <code>fin</code>, <code>nom</code>, <code>unité</code> ou{" "}
        <code>secret</code>.
      </p>

      <h3>Cacher une valeur</h3>
      <Essai>{`salaire = 987654 parce que {"motif": "contrat", "secret": vrai}
tranche = "B"
si salaire > 500000:
    tranche = "C" parce que "barème de 2026"

pourquoi salaire
pourquoi tranche en clair`}</Essai>
      <p>
        Un nombre calculé à partir d'une valeur secrète, lui, se voit. Masquez-le de même s'il permet de la retrouver.
      </p>

      <h3>Comparer deux résultats</h3>
      <Essai>{`importer explications

fonction net(base, avance):
    résultat = base - avance
    pourquoi résultat en données comme trace
    retourner trace

afficher(explications.raconter(net(300, 30), net(300, 45)))`}</Essai>
      <p>
        <code>en données</code> donne un dictionnaire, ou du JSON sans <code>comme</code>. <code>explications.aplatir</code> en fait une
        ligne par étape, pour un tableur ou un outil d'audit.
      </p>
      <p className="note">
        <strong>À savoir.</strong> Un programme qui contient <code>pourquoi</code> est suivi en entier, ce qui ralentit beaucoup une longue
        boucle. L'explication s'arrête à 6 niveaux et 40 lignes, et l'annonce. Ce qui se passe dans une bibliothèque Python n'est pas
        suivi.
      </p>

      <h2>
        <code>toujours</code> : une formule à jour
      </h2>
      <Essai>{apercu.toujours.code}</Essai>
      <p>
        Une formule travaille quand on la lit. Feron garde son résultat avec ce qu'elle a lu : variables, listes, dictionnaires, objets,
        même imbriqués. Tant que rien n'a changé, il le rend tel quel. Sinon, seules les formules touchées se refont. Aucun total à
        moitié à jour n'est visible, et l'ordre des lignes n'a pas d'effet.
      </p>
      <Essai>{`classe Facture:
    fonction __créer__(soi):
        soi.lignes = []

    toujours total = somme([q * prix pour q, prix dans soi.lignes])

f = Facture()
f.lignes.ajouter((3, exact("2.50")))
afficher(f.total)
f.lignes.ajouter((1, exact("10.00")))
afficher(f.total)`}</Essai>
      <p>
        L'heure, le hasard, un fichier, un objet Python ou une fonction qui modifie quelque chose sont relus à chaque fois : Feron ne
        surveille rien d'extérieur en silence. Une propriété de classe, comme ci-dessus, est aussi refaite à chaque lecture.
      </p>

      <h2>
        <code>tout ou rien</code> : annuler ce qui a échoué
      </h2>
      <Essai>{apercu.toutOuRien.code}</Essai>
      <p>
        Si une erreur sort du bloc, les variables, les listes, les dictionnaires et les objets redeviennent ce qu'ils étaient. Un bloc
        placé dans un autre s'annule seul ; ce qu'il a réussi n'est définitif qu'à la fin du bloc extérieur.
      </p>

      <h3>Avec une base de données</h3>
      <Code langue="feron">{`importer base

b = base.ouvrir_base("postgresql://qui:secret@machine/boutique")
tout ou rien:
    b.exécuter("update comptes set solde = solde - ? where nom = ?", [100, "Awa"])
    b.exécuter("update comptes set solde = solde + ? where nom = ?", [100, "Koffi"])
    exige b.lire_une("select solde from comptes where nom = 'Awa'")["solde"] >= 0`}</Code>
      <p>
        La bibliothèque <code>base</code> emploie les vraies transactions de SQLite, PostgreSQL, MariaDB et MySQL, et leurs points de
        sauvegarde. Elle est essayée avec ces quatre bases à chaque changement, connexion coupée et programme arrêté net compris.
      </p>
      <Tableau
        titres={["Ce qui arrive", "Ce que Feron garantit"]}
        lignes={[
          ["Le bloc échoue", "La base annule, la mémoire est remise"],
          ["La base refuse de valider", "La mémoire est remise aussi"],
          ["La connexion se coupe pendant la validation", "`ErreurIncertaine` : la base a peut-être tout gardé, relisez-la"],
          ["Un autre programme écrit au même endroit", "`ErreurConflit` : `transactions.rejouer(f)` recommence le bloc"],
          ["Deux bases dans un même bloc", "Refusé : aucune ne sait annuler ce qu'elle a validé"],
          ["Un fichier écrit, un texte affiché, une requête envoyée", "**Rien ne revient**"],
        ]}
      />

      <h3>Un paiement, un SMS, un e-mail</h3>
      <p>Aucune annulation ne rattrape un paiement parti. Le module fourni transactions aide à l'encadrer.</p>
      <Essai>{`importer transactions

fonction réserver(complet):
    tout ou rien:
        afficher("billet réservé")
        transactions.compenser(fonction(): afficher("billet rendu"))
        transactions.après_validation(fonction(): afficher("confirmation envoyée"))
        si complet:
            échouer("hôtel complet")

réserver(faux)
essayer:
    réserver(vrai)
sauf comme e:
    afficher(e)`}</Essai>
      <p>
        Pour ne perdre ni répéter un envoi, même si le programme s'arrête, la bibliothèque <code>envois</code> range la demande dans la
        même transaction que les données, puis l'envoie avec une clé unique. Un envoi sans réponse devient « incertain » : le programme
        demande au service ce qu'il a reçu, puis tranche.{" "}
        <a href={`${DEPOT}/tree/main/applications/virements`}>Un exemple complet</a>.
      </p>

      <h2>Les trois ensemble</h2>
      <Essai>{`compte = {"crédit": 500000, "débit": 0}
toujours solde = compte["crédit"] - compte["débit"]

fonction retirer(montant):
    tout ou rien:
        compte["débit"] += montant parce que f"retrait de {montant}"
        exige solde >= 0, f"il manquerait {-solde}"

retirer(100000)
essayer:
    retirer(900000)
sauf ErreurContrat comme e:
    afficher("Refusé :", e)
pourquoi solde`}</Essai>
      <p>
        Pendant le bloc, la formule voit la modification : c'est ce qui permet à <code>exige</code> de la juger. Après une annulation, la
        formule et l'explication retrouvent l'état d'avant, comme si rien n'avait eu lieu.
      </p>

      <h2>Mesures</h2>
      <p>Temps médian sur des machines de GitHub, du lancement à la fin. Les programmes d'une ligne donnent la même réponse.</p>
      <h3>Sous Linux</h3>
      <Mesures
        releve={linux.resultats}
        colonnes={[
          ["à la main", "Écrit sans `toujours`"],
          ["complet", "Formules toujours refaites"],
          ["nouveau", "Avec la mémoire de `toujours`"],
        ]}
      />
      <Mesures
        releve={linux.resultats}
        colonnes={[
          ["ancien", "Feron 0.14.0"],
          ["nouveau", "Feron 0.15.0"],
        ]}
      />
      <p>
        Une donnée qui change avant chaque lecture ne gagne rien, et ne perd rien. Trois totaux recalculés à la main au bon endroit
        restent plus rapides : <code>toujours</code> évite d'avoir à trouver cet endroit, et de l'oublier.
      </p>
      <h3>Sous Windows</h3>
      <Mesures
        releve={windows.resultats}
        colonnes={[
          ["ancien", "Feron 0.14.0"],
          ["nouveau", "Feron 0.15.0"],
        ]}
      />
      <p>
        <a href="/mesures/piliers/mesurer.py">Le script</a> et ses programmes sont dans{" "}
        <a href={`${DEPOT}/tree/main/site/public/mesures/piliers`}>le dépôt</a>, pour les refaire chez vous.
      </p>

      <h2>Les erreurs fréquentes</h2>
      <h3>Rattraper l'erreur à l'intérieur du bloc</h3>
      <p>
        <code>tout ou rien</code> annule quand une erreur <em>sort</em> du bloc. Ici, elle est rattrapée avant : le stock reste négatif.
        Placez <code>essayer</code> autour du bloc, pas dedans.
      </p>
      <Essai>{`stock = {"riz": 5}

tout ou rien:
    essayer:
        stock["riz"] -= 8
        exige stock["riz"] >= 0, "stock insuffisant"
    sauf comme erreur:
        afficher("Erreur :", erreur)

afficher(stock)`}</Essai>
      <h3>Donner une valeur à une formule</h3>
      <Essai>{`toujours total = 2 + 3
total = 10`}</Essai>
      <h3>Une formule qui dépend d'elle-même</h3>
      <Essai>{`toujours a = b + 1
toujours b = a * 2
afficher(a)`}</Essai>

      <h2>Stable ou expérimental</h2>
      <p>
        <code>pourquoi</code>, <code>toujours</code> et <code>tout ou rien</code> font partie de la syntaxe gelée. <code>parce que</code>,{" "}
        <code>en clair</code>, <code>en données</code>, les modules transactions et explications, et les bibliothèques <code>base</code> et{" "}
        <code>envois</code> sont expérimentaux, depuis la 0.15.0.
      </p>

      <h2>Pour aller plus loin</h2>
      <ul>
        <li>
          <a href={`${DEPOT}/blob/main/docs/PILIERS.md`}>Le guide technique</a> : fonctionnement, garanties, limites et preuves.
        </li>
        <li>
          <a href={`${DEPOT}/tree/main/feron/exemples/metiers`}>Cinq exemples de métier</a> : paie, hôtel, commerce, production, administration.
        </li>
        <li>
          <Link href="/docs/exceptions">Gérer les erreurs</Link> : rattraper, puis signaler.
        </li>
      </ul>
    </>
  );
}
