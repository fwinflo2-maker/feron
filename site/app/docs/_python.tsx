import { Code } from "@/components/Code";
import { EXEMPLES, type Exemple } from "./_exemples-python";

/** Exemple qui demande Python : il ne s'exécute pas dans le navigateur. */
export function ExemplePython({ nom }: { nom: keyof typeof EXEMPLES }) {
  const { code, resultat }: Exemple = EXEMPLES[nom];
  return (
    <>
      <Code titre={`${nom}.feron`}>{code}</Code>
      {resultat && (
        <Code langue="texte" titre="Résultat">
          {resultat}
        </Code>
      )}
    </>
  );
}
