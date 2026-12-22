import { executerIci } from "@/lib/feron-construction";
import { colorer } from "./Code";

// Le programme de l'accueil, découpé en passages commentés. Les deux fichiers
// tournent tels quels avec la commande feron ; la console du site n'a pas de
// fichiers, la construction les vérifie donc mis bout à bout.
type Passage = { titre: string; texte: string; code: string };

const IMPORT = "depuis monnaie importer en_francs\n\n";

const FICHIERS: { nom: string; passages: Passage[] }[] = [
  {
    nom: "monnaie.feron",
    passages: [
      {
        titre: "Un module",
        texte: "Chaque fichier peut servir aux autres. Celui-ci sépare les milliers d'un montant avec un texte formaté.",
        code: `fonction en_francs(montant):
    retourner f"{montant:,.0f} F".remplacer(",", " ")`,
      },
    ],
  },
  {
    nom: "boutique.feron",
    passages: [
      {
        titre: "Une classe",
        texte: "Une boutique retient son nom, son stock et sa caisse. Le mot soi désigne la boutique elle-même.",
        code: `${IMPORT}classe Boutique:
    fonction __créer__(soi, nom):
        soi.nom = nom
        soi.stock = {}
        soi.caisse = 0
`,
      },
      {
        titre: "Ses méthodes",
        texte: "Chaque article du stock est un dictionnaire. Quand il n'en reste pas assez, échouer refuse la vente.",
        code: `    fonction ranger(soi, article, prix, quantité=1):
        soi.stock[article] = {"prix": prix, "reste": quantité}

    fonction vendre(soi, article, quantité=1):
        fiche = soi.stock[article]
        si quantité > fiche["reste"]:
            échouer(ErreurValeur(f"il reste {fiche['reste']} {article}"))
        fiche["reste"] -= quantité
        soi.caisse += fiche["prix"] * quantité
`,
      },
      {
        titre: "Un objet",
        texte: "On crée la boutique, puis on remplit le stock. Nommer un argument rend l'appel plus clair.",
        code: `boutique = Boutique("Chez Awa")
boutique.ranger("cahier", 500, quantité=10)
boutique.ranger("stylo", 150, quantité=3)
`,
      },
      {
        titre: "Une erreur rattrapée",
        texte: "La deuxième vente est refusée, et la boucle passe à la suivante.",
        code: `pour article, quantité dans [("cahier", 4), ("stylo", 5), ("stylo", 2)]:
    essayer:
        boutique.vendre(article, quantité)
        afficher(f"Vendu : {quantité} {article}")
    sauf ErreurValeur comme erreur:
        afficher(f"Refusé : {erreur}")
`,
      },
      {
        titre: "Une liste calculée",
        texte: "Une seule expression parcourt le stock et garde les articles à commander.",
        code: `à_commander = [
    nom pour nom, fiche dans boutique.stock.éléments()
    si fiche["reste"] < 5
]
afficher(f"{boutique.nom} a encaissé {en_francs(boutique.caisse)}")
afficher("À commander :", à_commander)`,
      },
    ],
  },
];

export async function Programme() {
  const source = FICHIERS.flatMap((f) => f.passages.map((p) => p.code)).join("\n");
  const { sortie, erreur } = await executerIci(source.replace(IMPORT, "\n"));
  if (erreur) throw new Error(`Programme de l'accueil : ${erreur.rendu}`);
  return (
    <div className="programme">
      {FICHIERS.map((f) => (
        <section key={f.nom} aria-label={`Fichier ${f.nom}`}>
          <h3>{f.nom}</h3>
          {f.passages.map((p) => (
            <div className="passage" key={p.titre}>
              <div className="lecture">
                <h4>{p.titre}</h4>
                <p>{p.texte}</p>
              </div>
              <pre>
                <code>{colorer(p.code, "feron")}</code>
              </pre>
            </div>
          ))}
        </section>
      ))}
      <section className="programme-resultat" aria-label="Résultat du programme">
        <h3>feron boutique.feron</h3>
        <pre>{sortie.trimEnd()}</pre>
      </section>
    </div>
  );
}
