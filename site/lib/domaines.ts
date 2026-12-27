// Des programmes qui emploient une bibliothèque de Python, et ce qu'ils
// produisent. Le navigateur n'a pas Python : `.github/apercu/domaines.mjs` les
// exécute avec Feron et compare chaque réponse à celle qui est montrée ici.

export type Domaine = {
  nom: string;
  bibliotheque: string;
  paquets: string;
  promesse: string;
  texte: string;
  code: string;
  /** Ce que le programme écrit, ou répond quand on ouvre sa page. */
  reponse?: string;
  /** L'adresse ouverte, pour un site. */
  adresse?: string;
  /** L'image qu'il enregistre, dans `public/domaines`. */
  image?: string;
};

export const VENTES = `ville,montant
Lomé,1250
Kara,480
Lomé,2100
Sokodé,760
Kara,990
Lomé,640
Sokodé,1180
Atakpamé,870
Kara,1530
`;

export const DOMAINES: Domaine[] = [
  {
    nom: "Graphiques",
    bibliotheque: "Matplotlib",
    paquets: "matplotlib",
    promesse: "Cinq chiffres deviennent une image à présenter.",
    texte: "L'image de droite sort telle quelle de ce programme.",
    code: `importer matplotlib.pyplot comme plt

jours = ["lundi", "mardi", "mercredi", "jeudi", "vendredi"]
ventes = [12, 7, 15, 9, 18]
couleurs = ["#ff7f33" si v == maximum(ventes) sinon "#2f8fd0" pour v dans ventes]

plt.figure(figsize=[7, 4.4])
plt.bar(jours, ventes, color=couleurs)
plt.title("Ventes de la semaine")
plt.savefig("ventes.png", dpi=150)`,
    image: "ventes.png",
  },
  {
    nom: "Intelligence artificielle",
    bibliotheque: "scikit-learn",
    paquets: "scikit-learn",
    promesse: "Votre programme apprend à lire des chiffres écrits à la main.",
    texte: "Il s'entraîne sur 1 347 images, puis passe l'examen sur 450 autres, jamais vues.",
    code: `depuis sklearn.datasets importer load_digits
depuis sklearn.model_selection importer train_test_split
depuis sklearn.svm importer SVC

chiffres = load_digits()
parts = train_test_split(chiffres.data, chiffres.target, random_state=0)
images, examen, noms, réponses = parts

modèle = SVC(gamma=0.001)
modèle.fit(images, noms)

note = modèle.score(examen, réponses)
afficher("Images à lire :", longueur(examen))
afficher(f"Bien lues : {note * 100:.1f} %")`,
    reponse: `Images à lire : 450
Bien lues : 99.6 %`,
  },
  {
    nom: "Données",
    bibliotheque: "pandas",
    paquets: "pandas",
    promesse: "Un fichier de ventes devient un classement.",
    texte: "Neuf lignes ici ; le programme ne change pas pour un fichier bien plus long.",
    code: `importer pandas comme pd

ventes = pd.read_csv("ventes.csv")
totaux = ventes.groupby("ville")["montant"].sum()
classement = totaux.sort_values(ascending=faux)

pour ville, montant dans classement.items():
    afficher(f"{ville:<10}{montant:>6} €")`,
    reponse: `Lomé        3990 €
Kara        3000 €
Sokodé      1940 €
Atakpamé     870 €`,
  },
  {
    nom: "Sites web",
    bibliotheque: "Flask",
    paquets: "flask",
    promesse: "Votre site répond, en huit lignes.",
    texte: "Lancez le programme, ouvrez l'adresse : la page s'adresse à la personne qui la visite.",
    code: `depuis flask importer Flask

app = Flask("boutique")

@app.route("/bonjour/<nom>")
fonction bonjour(nom):
    retourner f"Bonjour {nom}, la boutique est ouverte."

app.run(port=5000)`,
    adresse: "localhost:5000/bonjour/Awa",
    reponse: "Bonjour Awa, la boutique est ouverte.",
  },
  {
    nom: "Calcul",
    bibliotheque: "NumPy",
    paquets: "numpy",
    promesse: "La mesure suspecte se signale d'elle-même.",
    texte: "Moyenne, écarts et alerte : le calcul porte sur tout le tableau à la fois.",
    code: `importer numpy comme np

mesures = np.array([12.1, 11.8, 12.6, 14.9])
écarts = np.abs(mesures - np.mean(mesures))

afficher(f"Moyenne : {np.mean(mesures):.2f}")
pour mesure, écart dans associer(mesures, écarts):
    si écart > 2:
        afficher("À vérifier :", mesure)`,
    reponse: `Moyenne : 12.85
À vérifier : 14.9`,
  },
];
