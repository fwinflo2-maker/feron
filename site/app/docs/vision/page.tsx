import type { Metadata } from "next";
import Link from "next/link";
import { DEPOT } from "@/lib/site";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Vision",
  description: "Pourquoi Feron existe, ce qu'il apprend des autres langages, ses axes de recherche et ses critères.",
};

const LANGAGES = [
  ["Python", "Se lit facilement et dispose d'un choix immense de bibliothèques", "Plus lent que les langages compilés dans les calculs purs ; beaucoup d'erreurs ne se voient qu'à l'exécution", "La clarté, et l'accès à ces bibliothèques"],
  ["Rust", "Vérifie la mémoire à la compilation et reste très rapide", "Demande un long apprentissage, compile lentement", "Le socle de l'interpréteur, et le soin des messages d'erreur"],
  ["C et C++", "Donnent un contrôle complet de la machine", "Une faute de mémoire peut devenir une faille", "L'interface C, par laquelle les langages se parlent"],
  ["Java", "Fait encore tourner des programmes écrits il y a vingt ans", "Écriture longue, démarrage et mémoire plus lourds", "La promesse de stabilité"],
  ["Go", "Compile vite, rend simples les tâches simultanées, livre un seul fichier", "Limite volontairement ce que l'on peut exprimer", "Des outils fournis avec le langage"],
  ["JavaScript et TypeScript", "S'exécutent partout où il y a un navigateur ; les types s'ajoutent peu à peu", "Des conversions automatiques qui surprennent", "Essayer sans rien installer"],
  ["Kotlin", "A modernisé un univers existant sans rompre avec lui", "Dépend surtout des outils de Java", "Grandir à côté d'un écosystème, pas contre lui"],
];

const CRITERES = [
  ["Performances", "Temps d'exécution de programmes équivalents", "Mesuré"],
  ["Démarrage", "Temps d'un programme d'une ligne", "Mesuré"],
  ["Mémoire", "Mémoire maximale du même programme", "Mesuré"],
  ["Temps de compilation", "Attente avant l'exécution", "Sans objet : rien n'est compilé"],
  ["Erreurs", "Part des fautes courantes signalées avec la bonne ligne et une correction", "À mesurer"],
  ["Sécurité", "Programmes invalides qui font planter l'interpréteur", "Aucun dans la suite de tests"],
  ["Portabilité", "Systèmes où les tests passent", "Windows, Linux, macOS et navigateur"],
  ["Lisibilité", "Temps pour comprendre un programme inconnu", "À mesurer avec des lecteurs"],
  ["Productivité", "Temps pour écrire un programme juste", "À mesurer avec des utilisateurs"],
  ["Maintenance", "Programmes anciens qui fonctionnent encore", "Ceux livrés depuis la 0.3.0, relancés tels quels à chaque vérification"],
  ["Tâches simultanées", "Gain obtenu avec plusieurs cœurs", "Possible depuis la 0.6.0, à titre expérimental ; pas encore dans le relevé"],
  ["Écosystème", "Bibliothèques propres à Feron utilisées par d'autres", "Aucune aujourd'hui"],
];

export default function Vision() {
  return (
    <>
      <h1>Vision</h1>
      <p className="chapo">
        Ne pas suivre les limites de la programmation. Imaginer ce qui vient après. Cette page dit où va Feron, et ce qui
        reste à prouver.
      </p>

      <h2>Pourquoi un langage de plus</h2>
      <p>
        Presque tous les langages répandus empruntent leurs mots à l'anglais. C'est une habitude, pas une loi : un ordinateur
        n'exige aucune langue humaine. Feron part du français pour montrer qu'un langage complet peut naître ailleurs, avec
        sa grammaire, son interpréteur et ses propres choix.
      </p>
      <p>
        Il ne s'adresse donc pas aux seules personnes que l'anglais arrête. Il s'adresse à celles qui veulent apprendre plus
        vite, enseigner plus clairement, relire une règle avec des collègues qui ne codent pas, ou participer à un langage
        dès ses débuts, quel que soit leur pays.
      </p>

      <h2>La question qui nous guide</h2>
      <p>
        Qu'est-ce que Feron pourrait faire mieux, plus vite, plus simplement ou plus sûrement que les solutions existantes ?
        Tant qu'une réponse n'est pas mesurée, elle reste une intention. Les{" "}
        <Link href="/docs/mesures">mesures</Link> le montrent déjà devant Python sur onze programmes de vingt-six, démarrage
        compris ; les autres points se prouveront de la même façon.
      </p>

      <h2>Ce que les autres nous apprennent</h2>
      <Tableau titres={["Langage", "Ce qu'il réussit", "Ce qu'il coûte", "Ce que Feron en retient"]} lignes={LANGAGES} />

      <h2>Les axes de travail</h2>
      <p>
        Moteur, performance, compilation, mémoire, types, tâches simultanées, sécurité, bibliothèques et outils : la page{" "}
        <Link href="/technologie">Technologie</Link> donne l'état réel de chacun. Les cinq générations, avec leurs objectifs et
        leurs critères, sont dans la <Link href="/docs/feuille-de-route">feuille de route</Link>.
      </p>

      <h2>Ce qui compterait comme un progrès</h2>
      <p>
        Chaque critère a une façon de se vérifier. Les résultats déjà obtenus, bons ou mauvais, sont dans la page{" "}
        <Link href="/docs/mesures">Mesures</Link>.
      </p>
      <Tableau titres={["Critère", "Comment le vérifier", "État"]} lignes={CRITERES} />

      <h2>Participer</h2>
      <p>
        Un programme qui
        surprend, une erreur mal expliquée ou une idée argumentée font avancer le langage :{" "}
        <a href={`${DEPOT}/issues`}>ouvrez un ticket</a>.
      </p>
    </>
  );
}
