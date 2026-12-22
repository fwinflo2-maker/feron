import type { Metadata } from "next";
import { Console } from "@/components/Console";

export const metadata: Metadata = {
  title: "Console",
  description: "Écrivez et exécutez du code Feron dans votre navigateur, et observez les jetons et l'arbre.",
};

export default function PageConsole() {
  return (
    <div className="page">
      <div className="cadre">
        <h1>Console</h1>
        <p>
          Écrivez une expression par ligne. Les vues Jetons et Arbre montrent comment l'interpréteur a compris votre
          programme. Votre code reste sur votre appareil ; Partager crée un lien qui le contient.
        </p>
        <Console lignes={10} partage />
      </div>
    </div>
  );
}
