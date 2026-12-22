"use client";

import { useState } from "react";
import { Code } from "./Code";
import { Commande } from "./Commande";

// Ces programmes demandent Feron et Python sur l'ordinateur : le site ne les
// exécute pas.
const DOMAINES = [
  {
    nom: "Calcul",
    bibliotheque: "NumPy",
    paquets: "numpy",
    texte: "Des mesures, leur moyenne, et l'alerte pour celles qui s'en éloignent trop.",
    code: `importer numpy comme np

mesures = np.array([12.1, 11.8, 12.6, 14.9])
écarts = np.abs(mesures - np.mean(mesures))

pour mesure, écart dans associer(mesures, écarts):
    si écart > 2:
        afficher("À vérifier :", mesure)`,
  },
  {
    nom: "Données",
    bibliotheque: "pandas",
    paquets: "pandas",
    texte: "Un fichier de ventes, regroupé par ville, puis les cinq meilleurs totaux.",
    code: `importer pandas comme pd

ventes = pd.read_csv("ventes.csv")
par_ville = ventes.groupby("ville")["montant"].sum()

afficher(par_ville.sort_values(ascending=faux).head(5))`,
  },
  {
    nom: "Web",
    bibliotheque: "Flask",
    paquets: "flask",
    texte: "Un site d'une page, servi sur votre ordinateur à l'adresse localhost:5000.",
    code: `depuis flask importer Flask

app = Flask("boutique")

@app.route("/bonjour/<nom>")
fonction bonjour(nom):
    retourner f"Bonjour {nom}, la boutique est ouverte."

app.run(port=5000)`,
  },
  {
    nom: "Stockage",
    bibliotheque: "sqlite3",
    paquets: "",
    texte: "Un stock gardé dans un fichier, qu'on retrouve à l'exécution suivante. sqlite3 est fournie avec Python : rien à installer.",
    code: `importer sqlite3

base = sqlite3.connect("boutique.db")
base.execute("CREATE TABLE IF NOT EXISTS stock (article TEXT, reste INTEGER)")
base.execute("INSERT INTO stock VALUES (?, ?)", ["cahier", 6])
base.commit()

pour article, reste dans base.execute("SELECT * FROM stock"):
    afficher(f"{article} : {reste}")`,
  },
  {
    nom: "Graphiques",
    bibliotheque: "Matplotlib",
    paquets: "matplotlib",
    texte: "Un diagramme en barres, enregistré dans une image.",
    code: `importer matplotlib.pyplot comme plt

jours = ["lundi", "mardi", "mercredi", "jeudi", "vendredi"]
ventes = [12, 7, 15, 9, 18]

plt.bar(jours, ventes)
plt.title("Ventes de la semaine")
plt.savefig("ventes.png")`,
  },
  {
    nom: "Apprentissage",
    bibliotheque: "TensorFlow",
    paquets: "tensorflow",
    texte: "La dérivée de y = v² + 2v pour v = 3. TensorFlow entraîne ses modèles avec ce calcul ; ici, il donne 8. Sous Windows, il demande aussi le composant Microsoft Visual C++ Redistributable.",
    code: `importer tensorflow comme tf

v = tf.Variable(3.0)
avec tf.GradientTape() comme bande:
    y = v ** 2 + 2 * v

afficher("dérivée :", bande.gradient(y, v).numpy())`,
  },
];

export function Bibliotheques() {
  const [choix, setChoix] = useState(0);
  const d = DOMAINES[choix];
  return (
    <div>
      <div className="domaines" role="group" aria-label="Domaine">
        {DOMAINES.map((x, i) => (
          <button key={x.nom} type="button" aria-pressed={i === choix} onClick={() => setChoix(i)}>
            {x.nom}
          </button>
        ))}
      </div>
      <div className="domaine" key={choix}>
        <Code>{d.code}</Code>
        <div>
          <h3>Avec {d.bibliotheque}</h3>
          <p>{d.texte}</p>
          {d.paquets && <Commande>{`feron installer ${d.paquets}`}</Commande>}
        </div>
      </div>
    </div>
  );
}
