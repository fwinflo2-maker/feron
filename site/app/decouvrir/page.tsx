import type { Metadata } from "next";
import Image from "next/image";
import Link from "next/link";
import { Essai } from "@/components/Console";
import { NOMBRE_EXEMPLES } from "@/lib/exemples";
import { LECONS } from "@/lib/visite";
import "../univers.css";

export const metadata: Metadata = {
  title: "Découvrir",
  description:
    "Ce qui fait l'identité de Feron : des mots français, un moteur à lui, et trois instructions pour suivre, annuler et expliquer. Et tout pour créer autour.",
};

const AUTOUR = [
  { href: "/atlas", titre: "Un site web, même en 3D", texte: "Avec Atlas, une page, un formulaire ou une scène en relief s'écrit en Feron.", image: "/atlas/quartier.webp", largeur: 1800, hauteur: 1125, alt: "La maquette 3D d'un quartier, un site fait avec Atlas." },
  { href: "/docs/ide", titre: "Une fenêtre dessinée à la souris", texte: "Dans Feron IDE, on pose les éléments et le programme s'écrit à côté.", image: "/ecran/ide-libre.png", largeur: 1280, hauteur: 800, alt: "Le mode dessin de Feron IDE." },
];

const PORTES = [
  { href: `/visite/${LECONS[0].id}`, titre: "Apprendre pas à pas", texte: `${LECONS.length} leçons courtes, sans rien installer.` },
  { href: "/exemples", titre: "Lire des programmes", texte: `${NOMBRE_EXEMPLES} exemples à ouvrir et à modifier.` },
  { href: "/pourquoi", titre: "Comprendre le choix du français", texte: "Pour qui, et ce que l'on y gagne." },
  { href: "/docs/comparaison", titre: "Comparer avec d'autres langages", texte: "Le même programme en Feron, en Python et en JavaScript." },
  { href: "/docs/vision", titre: "Voir où va le projet", texte: "Ce que Feron apprend des autres, et ce qu'il doit prouver." },
];

export default function Decouvrir() {
  return (
    <div className="page univers">
      <div className="cadre">
        <h1>Découvrir Feron</h1>
        <p className="chapeau">
          Un langage de programmation en français, avec son propre moteur écrit en Rust. Il est fait pour les programmes qui
          doivent rendre des comptes : une paie, une facture, un stock. Autour de lui, de quoi en faire un site, une application
          ou un outil.
        </p>

        <div className="idees">
          <section>
            <div>
              <h2>Une formule reste juste.</h2>
              <p>
                Avec <code>toujours</code>, une valeur suit celles dont elle dépend, comme une cellule de tableur.
              </p>
            </div>
            <Essai>{`panier = [1200, 800]
toujours total = somme(panier)

panier.ajouter(500)
afficher("Total :", total)`}</Essai>
          </section>
          <section>
            <div>
              <h2>Une opération ratée s'efface.</h2>
              <p>
                Avec <code>tout ou rien</code>, la mémoire redevient ce qu'elle était si le bloc échoue.
              </p>
            </div>
            <Essai>{`stock = {"riz": 5}

tout ou rien:
    stock["riz"] = stock["riz"] - 8
    si stock["riz"] < 0:
        échouer("stock insuffisant")
sauf comme erreur:
    afficher("Annulé :", erreur)

afficher(stock)`}</Essai>
          </section>
          <section>
            <div>
              <h2>Un résultat s'explique.</h2>
              <p>
                Avec <code>pourquoi</code>, le programme remonte la chaîne de ses propres calculs.
              </p>
            </div>
            <Essai>{`prix = 1500
quantité = 4
total = prix * quantité
si quantité > 3:
    total = total - 500

pourquoi total`}</Essai>
          </section>
        </div>
        <p>
          Pour changer un nombre et voir la suite, recopiez-les dans la <Link href="/console">console</Link>. Leurs règles et leurs limites sont dans{" "}
          <Link href="/docs/pourquoi">Expliquer, suivre, annuler</Link>.
        </p>

        <section className="suite-univers">
          <h2>Puis en faire quelque chose.</h2>
          <ul className="autour">
            {AUTOUR.map((a) => (
              <li key={a.href}>
                <Link href={a.href}>
                  <Image src={a.image} alt={a.alt} width={a.largeur} height={a.hauteur} sizes="(max-width: 800px) 92vw, 560px" />
                  <strong>{a.titre}</strong>
                </Link>
                <p>{a.texte}</p>
              </li>
            ))}
          </ul>
        </section>

        <section className="suite-univers">
          <h2>Par où entrer.</h2>
          <ul className="portes">
            {PORTES.map((p) => (
              <li key={p.href}>
                <Link href={p.href}>{p.titre}</Link>
                <p>{p.texte}</p>
              </li>
            ))}
          </ul>
        </section>
      </div>
    </div>
  );
}
