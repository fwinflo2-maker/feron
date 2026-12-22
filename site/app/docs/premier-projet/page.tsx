import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";

export const metadata: Metadata = {
  title: "Un premier vrai projet",
  description: "Construire pas à pas une caisse de boutique en Feron, en plusieurs fichiers, avec classes, erreurs et tests.",
};

export default function PremierProjet() {
  return (
    <>
      <h1>Un premier vrai projet</h1>
      <p className="chapo">
        Nous allons construire la caisse d'une petite boutique : un catalogue, un panier, un ticket et des tests. Le
        projet est écrit entièrement en Feron et ne demande pas Python.
      </p>
      <p>
        Il faut avoir <Link href="/docs/demarrer">installé Feron</Link> et connaître les bases de la{" "}
        <Link href="/visite">visite guidée</Link>. Chaque résultat montré ici est celui du programme.
      </p>

      <h2>1. Créer le projet</h2>
      <Code langue="texte">{`feron nouveau boutique
cd boutique`}</Code>
      <p>
        La commande crée un dossier avec un programme de départ, <code>principal.feron</code>. À la fin, le projet aura
        cette forme :
      </p>
      <Code langue="texte">{`boutique/
  principal.feron       le programme que l'on lance
  catalogue.feron       les produits et leur stock
  panier.feron          les achats d'un client
  rapports/
    ticket.feron        la mise en page du ticket
  tests.feron           les vérifications`}</Code>

      <h2>2. Décrire les produits</h2>
      <p>
        Un produit a un nom, un prix et un stock. Retirer plus que le stock est impossible : nous créons une{" "}
        <Link href="/docs/exceptions">erreur</Link> pour ce cas, afin que la caisse puisse y répondre.
      </p>
      <Code titre="catalogue.feron">{`classe ErreurBoutique(Erreur):
    """Point de départ de toutes les erreurs de la boutique."""


classe ProduitInconnu(ErreurBoutique):
    rien


classe StockInsuffisant(ErreurBoutique):
    fonction __créer__(soi, produit, demande):
        parent().__créer__(f"{produit.nom} : {demande} demandés, {produit.stock} en stock")
        soi.produit = produit


classe Produit:
    fonction __créer__(soi, nom, prix, stock):
        soi.nom = nom
        soi.prix = prix
        soi.stock = stock

    fonction sortir(soi, quantité):
        si quantité > soi.stock:
            échouer(StockInsuffisant(soi, quantité))
        soi.stock -= quantité


classe Catalogue:
    fonction __créer__(soi, produits):
        soi.produits = {p.nom: p pour p dans produits}

    fonction trouver(soi, nom):
        si non nom dans soi.produits:
            échouer(ProduitInconnu(f"« {nom} » n'est pas au catalogue"))
        retourner soi.produits[nom]`}</Code>
      <p>
        Le programme principal vérifie que tout fonctionne. Remplacez le contenu de <code>principal.feron</code> :
      </p>
      <Code titre="principal.feron">{`depuis catalogue importer Catalogue, Produit

catalogue = Catalogue([
    Produit("pain", 150, 20),
    Produit("lait", 600, 4),
    Produit("huile", 1450, 6),
])

lait = catalogue.trouver("lait")
lait.sortir(3)
afficher(lait.nom, lait.prix, "reste", lait.stock)`}</Code>
      <Code langue="texte" titre="feron principal.feron">{`lait 600 reste 1`}</Code>

      <h2>3. Remplir un panier</h2>
      <p>
        Le panier retient une quantité par produit. Le total est une <Link href="/docs/classes">propriété</Link> : il
        est recalculé chaque fois qu'on le lit, donc toujours juste.
      </p>
      <Code titre="panier.feron">{`classe Panier:
    fonction __créer__(soi, catalogue):
        soi.catalogue = catalogue
        soi.quantités = {}

    fonction ajouter(soi, nom, quantité=1):
        si quantité < 1:
            échouer(ErreurValeur("la quantité doit être au moins 1"))
        soi.catalogue.trouver(nom).sortir(quantité)
        soi.quantités[nom] = soi.quantités.obtenir(nom, 0) + quantité

    fonction lignes(soi):
        """Donne pour chaque produit son nom, la quantité et le montant."""
        retourner [
            (nom, n, n * soi.catalogue.trouver(nom).prix)
            pour nom, n dans soi.quantités.éléments()
        ]

    @propriété
    fonction total(soi):
        retourner somme(montant pour _, _, montant dans soi.lignes())

    fonction __longueur__(soi):
        retourner somme(soi.quantités.valeurs())`}</Code>
      <p>
        <code>ajouter</code> sort d'abord le produit du stock. Si le stock manque, l'erreur arrête la méthode avant que
        le panier ne change : les deux restent d'accord.
      </p>

      <h2>4. Imprimer le ticket</h2>
      <p>
        La mise en page va dans un dossier à part. Le reste du programme n'a pas à savoir à quoi ressemble un ticket. Les{" "}
        <Link href="/docs/textes">formats</Link> alignent les colonnes.
      </p>
      <Code titre="rapports/ticket.feron">{`fonction composer(panier, boutique):
    trait = "-" * 28
    lignes = [f"{boutique:^28}", trait]
    pour nom, quantité, montant dans panier.lignes():
        article = f"{quantité} x {nom}"
        lignes.ajouter(f"{article:<18}{montant:>8} F")
    total = "TOTAL"
    lignes += [trait, f"{total:<18}{panier.total:>8} F"]
    retourner "\\n".joindre(lignes)`}</Code>

      <h2>5. Assembler la caisse</h2>
      <p>
        Le programme principal traite une suite d'achats. Un achat impossible est signalé, et la caisse continue avec le
        suivant.
      </p>
      <Code titre="principal.feron">{`depuis catalogue importer Catalogue, ErreurBoutique, Produit
depuis panier importer Panier
depuis rapports.ticket importer composer

fonction principal():
    catalogue = Catalogue([
        Produit("pain", 150, 20),
        Produit("lait", 600, 4),
        Produit("huile", 1450, 6),
    ])
    panier = Panier(catalogue)

    pour nom, quantité dans [("pain", 3), ("lait", 5), ("riz", 1), ("huile", 2), ("pain", 1)]:
        essayer:
            panier.ajouter(nom, quantité)
        sauf ErreurBoutique comme e:
            afficher("Refusé :", e)

    afficher()
    afficher(composer(panier, "Boutique du Marché"))
    afficher(longueur(panier), "articles")

si __name__ == "__main__":
    principal()`}</Code>
      <Code langue="texte" titre="feron principal.feron">{`Refusé : lait : 5 demandés, 4 en stock
Refusé : « riz » n'est pas au catalogue

     Boutique du Marché     
----------------------------
4 x pain               600 F
2 x huile             2900 F
----------------------------
TOTAL                 3500 F
6 articles`}</Code>

      <h2>6. Vérifier avec des tests</h2>
      <p>
        Un test appelle le code et compare le résultat à celui que l'on attend. Quelques lignes suffisent pour écrire son
        propre outil.
      </p>
      <Code titre="tests.feron">{`depuis catalogue importer Catalogue, Produit, ProduitInconnu, StockInsuffisant
depuis panier importer Panier

résultats = []

fonction vérifier(nom, obtenu, attendu):
    résultats.ajouter(obtenu == attendu)
    si obtenu == attendu:
        afficher("ok    ", nom)
    sinon:
        afficher("ÉCHEC ", nom, ":", obtenu, "au lieu de", attendu)

fonction échoue_avec(classe_attendue, action):
    essayer:
        action()
    sauf classe_attendue:
        retourner vrai
    retourner faux

fonction panier_neuf():
    retourner Panier(Catalogue([Produit("pain", 150, 5), Produit("lait", 600, 2)]))

p = panier_neuf()
vérifier("un panier neuf est vide", (longueur(p), p.total), (0, 0))

p.ajouter("pain", 2)
p.ajouter("pain")
p.ajouter("lait")
vérifier("les quantités s'ajoutent", p.quantités, {"pain": 3, "lait": 1})
vérifier("le total suit", p.total, 1050)

vérifier("stock insuffisant", échoue_avec(StockInsuffisant, fonction(): p.ajouter("lait", 2)), vrai)
vérifier("le panier n'a pas changé", p.quantités["lait"], 1)
vérifier("produit inconnu", échoue_avec(ProduitInconnu, fonction(): p.ajouter("riz")), vrai)
vérifier("quantité nulle", échoue_avec(ErreurValeur, fonction(): p.ajouter("pain", 0)), vrai)

réussis = longueur([r pour r dans résultats si r])
afficher(réussis, "tests réussis sur", longueur(résultats))
quitter(0 si réussis == longueur(résultats) sinon 1)`}</Code>
      <Code langue="texte" titre="feron tests.feron">{`ok     un panier neuf est vide
ok     les quantités s'ajoutent
ok     le total suit
ok     stock insuffisant
ok     le panier n'a pas changé
ok     produit inconnu
ok     quantité nulle
7 tests réussis sur 7`}</Code>
      <p>
        Relancez ce fichier après chaque changement. S'il échoue, il se termine avec le code 1, ce qu'un script ou un
        service de tests sait lire.
      </p>

      <h2>Pour aller plus loin</h2>
      <ul>
        <li>Ajoutez une remise de 10 % au-dessus de 5 000 F, et le test qui va avec.</li>
        <li>
          Demandez les achats au clavier avec <code>demander</code>.
        </li>
        <li>
          Enregistrez les ventes dans un <Link href="/docs/fichiers">fichier</Link>, puis analysez-les avec{" "}
          <Link href="/docs/python-exemples">pandas</Link>.
        </li>
      </ul>
    </>
  );
}
