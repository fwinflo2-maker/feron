import type { Metadata } from "next";
import Link from "next/link";
import { Code } from "@/components/Code";
import { Tableau } from "../_tableau";

export const metadata: Metadata = {
  title: "Le réseau",
  description: "Interroger un service web, télécharger un fichier et répondre à des demandes HTTP avec Feron, sans Python.",
};

const FONCTIONS = [
  ["`obtenir(adresse, paramètres)`", "Demande une page ou des données"],
  ["`envoyer(adresse, valeur)`", "Envoie une valeur écrite en JSON"],
  ["`télécharger(adresse, chemin)`", "Écrit la réponse dans un fichier, une fois tout reçu"],
  ["`réponse.code`, `réponse.texte()`, `réponse.json()`", "Lit la réponse"],
  ["`réponse.vérifier()`", "Signale une erreur si la demande a été refusée"],
  ["`servir(répondeur, port=8000)`", "Reçoit plusieurs clients à la fois, et répond à une demande à la fois"],
];

export default function Reseau() {
  return (
    <>
      <h1>Le réseau</h1>
      <p className="chapo">Interroger un service web, télécharger un fichier ou répondre à des demandes, sans Python.</p>
      <p className="note">Module expérimental, depuis la 0.6.0. La console du navigateur n'y a pas accès.</p>

      <h2>Répondre à des demandes</h2>
      <Code titre="serveur.fe">{`importer réseau

fonction répondre(demande):
    si demande.chemin == "/":
        retourner réseau.page("<h1>Bonjour</h1>")
    si demande.chemin == "/total":
        prix = [entier(p) pour p dans demande.paramètres.obtenir("prix", "0").séparer(",")]
        retourner {"total": somme(prix)}
    retourner réseau.Envoi("Page inconnue", 404)

réseau.servir(répondre, port=8765, demandes=2)`}</Code>
      <p>
        Ce programme s'arrête après deux réponses. Sans <code>demandes</code>, il répond jusqu'à Ctrl+C. Il n'écoute que
        sur votre ordinateur, sauf si vous donnez un autre <code>hôte</code>.
      </p>
      <p>
        Depuis la <Link href="/docs/version-0-11">0.11.0</Link>, plusieurs clients sont reçus à la fois : celui qui envoie
        lentement sa demande ne fait pas attendre les autres. Votre fonction, elle, traite une demande après l'autre.
      </p>

      <h2>Demander</h2>
      <p>Lancez le serveur, puis ce programme dans un second terminal.</p>
      <Code titre="client.fe">{`importer réseau

réponse = réseau.obtenir("http://127.0.0.1:8765/total", {"prix": "150,600"})
afficher(réponse.code, réponse.réussie)
afficher(réponse.json()["total"])

essayer:
    réseau.obtenir("http://127.0.0.1:8765/absente").vérifier()
rattraper réseau.ErreurRéponse comme erreur:
    afficher(erreur)`}</Code>
      <Code langue="texte" titre="feron client.fe">{`200 vrai
750
http://127.0.0.1:8765/absente a répondu 404`}</Code>

      <h2>Les fonctions</h2>
      <Tableau titres={["Écriture", "Effet"]} lignes={FONCTIONS} />
      <p>
        Une panne (nom inconnu, délai dépassé, certificat refusé) est une <code>ErreurRéseau</code>. Une adresse en{" "}
        <code>https</code> emploie le chiffrement ; un certificat refusé arrête l'échange, et aucune option ne passe
        outre.
      </p>
      <p>
        Les autres modules sont dans <Link href="/docs/bibliotheque">Modules fournis</Link>.
      </p>
    </>
  );
}
