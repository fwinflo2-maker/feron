import { Code } from "@/components/Code";
import { cellule } from "./_tableau";

export type Faute = { titre: string; code: string; message: string; texte: string };

/** Fautes courantes : le programme, le message exact de Feron et la correction. */
export function Fautes({ liste }: { liste: Faute[] }) {
  return (
    <>
      <h2>Les erreurs fréquentes</h2>
      {liste.map(({ titre, code, message, texte }) => (
        <section key={titre}>
          <h3>{titre}</h3>
          <Code>{code}</Code>
          <Code langue="texte" titre="Message de Feron">
            {message}
          </Code>
          <p>{cellule(texte)}</p>
        </section>
      ))}
    </>
  );
}
