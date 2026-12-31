import type { Metadata } from "next";
import Image from "next/image";
import Link from "next/link";
import type { CSSProperties } from "react";
import { Code } from "@/components/Code";
import { Scene3D } from "@/components/Scene3D";
import { A_PLAT, DEPOT_ATLAS, EN_RELIEF } from "@/lib/atlas";
import { ASTRES, HEURES, RADIO } from "@/lib/scenes";
import "../atlas.css";

export const metadata: Metadata = {
  title: "Atlas",
  description: "Atlas, le cadre web de Feron : des pages, des composants vivants et des scènes 3D écrits en français, servis par un moteur en Rust, sans Node.",
};

const [RADIO_3D, QUARTIER_3D, ORBITES_3D] = EN_RELIEF;

const MOTEUR = [
  ["Pages par fichiers", "Un dossier donne une adresse. Adresses variables, cadres emboîtés, gardes et pages d'erreur."],
  ["Composants vivants", "La page répond au clic et à la frappe. Leur état voyage signé : le visiteur ne peut pas l'inventer."],
  ["Scènes 3D", "Lumière, ombres, reflets et mouvement, décrits en Feron. Une scène change en glissant d'un état à l'autre."],
  ["Pages gardées", "Faites une fois, servies depuis la mémoire, refaites en arrière-plan. Ou écrites d'avance, pour n'importe quel hébergeur."],
  ["Formulaires et sessions", "Cookies signés. Une demande venue d'un autre site est refusée."],
  ["Adresses pour les programmes", "Une fonction GET ou POST renvoie du JSON. Le même dossier sert les pages et les données."],
  ["Un interpréteur par cœur", "Deux pages se calculent en même temps. Un visiteur lent n'en retient aucune."],
  ["Un atelier", "La page suit vos fichiers pendant que vous écrivez. Une faute s'y affiche avec sa ligne."],
];

export default function Atlas() {
  return (
    <div className="page-atlas">
      <section className="atlas-ciel">
        <Scene3D id="orbites" image={ORBITES_3D.image} alt={ORBITES_3D.alt} choix={ASTRES}>
          <h1>Atlas</h1>
          <div>
            <p>Le cadre web de Feron. Des pages, des composants vivants et des scènes 3D, écrits en français. Celle-ci tourne en vrai : tirez-la.</p>
            <p className="actions">
              <Link className="bouton" href="/docs/atlas">
                Créer un site
              </Link>
              <a className="bouton contour" href={DEPOT_ATLAS}>
                Voir le code
              </a>
            </p>
          </div>
        </Scene3D>
      </section>

      <section className="large atlas-code">
        <div>
          <h2>La 3D s'écrit comme une page.</h2>
          <p>
            Une boîte, une sphère, une place, une couleur. Atlas s'occupe de la lumière et des ombres. Changez une valeur : la forme
            glisse vers sa nouvelle place, et le visiteur garde son point de vue.
          </p>
          <p>Vous n'écrivez pas de JavaScript, et il n'y a pas de bibliothèque à ajouter.</p>
        </div>
        <Code langue="feron">{`depuis atlas importer Page, boîte, cylindre, scène, sphère


fonction page(demande):
    arbre = scène(
        "Un arbre sur une pelouse",
        boîte(6, 0.3, 6, 0.1, couleur="#9cc777"),
        cylindre(0.15, 1.5, place=(0, 0.9, 0), couleur="#7a4f35"),
        sphère(0.9, place=(0, 2.2, 0), couleur="#3f8f5b"),
        distance=14,
        tourne=8,
    )
    retourner Page(arbre, titre="Mon arbre")`}</Code>
      </section>

      <section className="atlas-radio">
        <Scene3D id="radio" image={RADIO_3D.image} alt={RADIO_3D.alt} depart={4} choix={RADIO}>
          <h2>Un produit qu'on démonte.</h2>
          <p>
            Onde vend une radio qui se répare. Choisissez sa couleur, remontez-la, faites-la tourner. <a href={RADIO_3D.source}>Le code du site</a>
          </p>
        </Scene3D>
      </section>

      <section className="atlas-quartier">
        <Scene3D id="quartier" image={QUARTIER_3D.image} alt={QUARTIER_3D.alt} depart={2} choix={HEURES}>
          <h2>Un quartier, du matin à la nuit.</h2>
          <p>
            Les Filaos fait visiter un projet avant le premier coup de pioche. À 21 h, les fenêtres s'allument. <a href={QUARTIER_3D.source}>Le code du site</a>
          </p>
        </Scene3D>
      </section>

      <div className="large atlas-tete">
        <h2>Et tout ce qu'un site doit savoir faire.</h2>
        <p>
          Une boutique, une réservation, un festival, un tableau de bord. Ces quatre sites sont complets, et les captures viennent du
          moteur. Les entreprises sont inventées.
        </p>
      </div>
      <ul className="pile-sites">
        {A_PLAT.map((s) => (
          <li key={s.id} style={{ "--fond": s.fond, "--encre": s.encre } as CSSProperties}>
            <div>
              <p className="genre">{s.genre}</p>
              <h3>{s.nom}</h3>
              <p>{s.texte}</p>
              <a href={s.source}>
                Lire son code<span className="invisible"> : {s.nom}</span>
              </a>
            </div>
            <Image src={s.image} alt={s.alt} width={1800} height={1125} sizes="(max-width: 900px) 92vw, 70vw" />
          </li>
        ))}
      </ul>

      <section className="atlas-moteur">
        <div className="large">
          <h2>Un seul moteur, du disque au navigateur.</h2>
          <p>Il est écrit en Rust et compris dans Feron. Ni Node, ni paquet à installer, ni étape de construction.</p>
          <dl>
            {MOTEUR.map(([nom, texte]) => (
              <div key={nom}>
                <dt>{nom}</dt>
                <dd>{texte}</dd>
              </div>
            ))}
          </dl>
          <pre>
            <code>{`feron atlas nouveau mon-site
cd mon-site
feron atlas développer`}</code>
          </pre>
          <p className="limites">
            En service, placez devant Atlas un serveur comme Caddy ou nginx : c'est lui qui apporte HTTPS et la compression. Les fichiers
            envoyés par un formulaire, les WebSockets et les modèles 3D tout faits (glTF) ne sont pas encore pris en charge.
          </p>
          <p className="suite-liens">
            <Link href="/docs/atlas">Le guide pour commencer</Link>
            <Link href="/telecharger">Télécharger Feron</Link>
            <a href={DEPOT_ATLAS}>Atlas sur GitHub</a>
          </p>
        </div>
      </section>
    </div>
  );
}
