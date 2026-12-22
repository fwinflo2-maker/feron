// Exemples de la documentation qui demandent Python. Le résultat affiché sur la
// page vient de `resultat` : à remplir avec la sortie réelle du programme, ou à
// laisser vide. Aucun résultat n'est écrit à la main.

/** `apres` : exemple à exécuter d'abord, dans le même dossier. */
export type Exemple = { page: string; apres?: string; code: string; resultat?: string };

const exemples = <C extends string>(e: Record<C, Exemple>) => e;

export const EXEMPLES = exemples({
  // --- Utiliser une bibliothèque -------------------------------------------
  moyenne: {
    page: "/docs/python",
    code: `importer numpy comme np

notes = np.array([12, 15, 9, 17])
afficher("Moyenne :", np.mean(notes))
afficher("Au-dessus de 10 :", notes[notes > 10])`,
    resultat: `Moyenne : 13.25
Au-dessus de 10 : [12 15 17]`,
  },
  imports: {
    page: "/docs/python",
    code: `importer math
importer json comme j
depuis datetime importer date, timedelta

afficher(math.sqrt(144))
afficher(j.dumps({"nom": "Awa", "notes": [12, 15]}))

départ = date(2026, 1, 30)
afficher(départ + timedelta(days=30))`,
    resultat: `12.0
{"nom": "Awa", "notes": [12, 15]}
2026-03-01`,
  },
  ensembles: {
    page: "/docs/python",
    code: `depuis builtins importer set

matin = set(["Awa", "Boris", "Chantal"])
soir = set(["Boris", "Chantal", "David"])
afficher("Toute la journée :", trier(matin & soir))
afficher("Au moins une fois :", trier(matin | soir))`,
    resultat: `Toute la journée : ["Boris", "Chantal"]
Au moins une fois : ["Awa", "Boris", "Chantal", "David"]`,
  },
  options: {
    page: "/docs/python",
    code: `importer json

fiche = {"prénom": "Awa", "ville": "Yaoundé", "inscrite": vrai}
afficher(json.dumps(fiche, ensure_ascii=faux, indent=2))`,
    resultat: `{
  "prénom": "Awa",
  "ville": "Yaoundé",
  "inscrite": true
}`,
  },
  fonctions_donnees: {
    page: "/docs/python",
    code: `importer re
depuis functools importer reduce

afficher(reduce(fonction(a, b): a * b, [1, 2, 3, 4]))

fonction doubler(trouvé):
    retourner texte(entier(trouvé.group()) * 2)

afficher(re.sub(r"\\d+", doubler, "3 pains et 12 œufs"))`,
    resultat: `24
6 pains et 24 œufs`,
  },
  classe_python: {
    page: "/docs/python",
    code: `depuis dataclasses importer dataclass
depuis json importer JSONEncoder

@dataclass
classe Point:
    x: entier
    y: entier = 0

afficher(Point(3), Point(1, 2) == Point(1, 2))

classe Encodeur(JSONEncoder):
    fonction default(soi, objet):
        retourner {"x": objet.x, "y": objet.y}

afficher(Encodeur().encode([Point(3), Point(1, 2)]))`,
    resultat: `Point(x=3, y=0) vrai
[{"x": 3, "y": 0}, {"x": 1, "y": 2}]`,
  },

  // --- NumPy, pandas, Flask ------------------------------------------------
  tableaux: {
    page: "/docs/python-exemples",
    code: `importer numpy comme np

ventes = np.array([[12, 7, 3], [15, 9, 4]])
afficher("Forme :", ventes.shape)
afficher("Première colonne :", ventes[:, 0])
afficher("Total par ligne :", ventes.sum(axis=1))

prix = np.array([150, 600, 1000])
afficher("Recettes :", ventes @ prix)`,
    resultat: `Forme : (2, 3)
Première colonne : [12 15]
Total par ligne : [22 28]
Recettes : [ 9000 11650]`,
  },
  ventes: {
    page: "/docs/guides/donnees",
    code: `importer pandas comme pd

ventes = pd.DataFrame({
    "ville": ["Douala", "Yaoundé", "Douala", "Yaoundé"],
    "produit": ["pain", "pain", "lait", "lait"],
    "quantité": [120, 80, 35, 50],
    "prix": [150, 150, 600, 600],
})
ventes["recette"] = ventes["quantité"] * ventes["prix"]

afficher(ventes[ventes["recette"] > 15000])
afficher(ventes.groupby("ville")["recette"].sum())`,
    resultat: `     ville produit  quantité  prix  recette
0   Douala    pain       120   150    18000
2   Douala    lait        35   600    21000
3  Yaoundé    lait        50   600    30000
ville
Douala     39000
Yaoundé    42000
Name: recette, dtype: int64`,
  },
  courbe: {
    page: "/docs/guides/graphiques",
    code: `importer matplotlib
matplotlib.use("Agg")
importer matplotlib.pyplot comme plt

mois = ["janv.", "févr.", "mars", "avr."]
pluie = [19, 55, 140, 171]

plt.bar(mois, pluie, color="#e4572e")
plt.title("Pluie par mois (mm)")
plt.savefig("pluie.png")
afficher("Image enregistrée : pluie.png")`,
    resultat: `Image enregistrée : pluie.png`,
  },
  site_web: {
    page: "/docs/guides/site-web",
    code: `depuis flask importer Flask, jsonify

app = Flask(__name__)
prix = {"pain": 150, "lait": 600}

@app.route("/")
fonction accueil():
    retourner "<h1>Bienvenue à la boutique</h1>"

@app.route("/prix/<produit>")
fonction lire_prix(produit):
    si non produit dans prix:
        retourner jsonify(erreur="produit inconnu"), 404
    retourner jsonify(produit=produit, prix=prix[produit])

si __name__ == "__main__":
    app.run(port=5000)`,
  },
  essai_site_web: {
    page: "/docs/guides/site-web",
    apres: "site_web",
    code: `depuis site_web importer app

client = app.test_client()
pour adresse dans ["/", "/prix/pain", "/prix/or"]:
    réponse = client.get(adresse)
    afficher(adresse, réponse.status_code)

afficher(client.get("/prix/pain").get_json())`,
    resultat: `/ 200
/prix/pain 200
/prix/or 404
{"prix": 150, "produit": "pain"}`,
  },
  page_web: {
    page: "/docs/python-exemples",
    code: `importer requests

essayer:
    réponse = requests.get("https://example.com", timeout=10)
    réponse.raise_for_status()
    afficher("Code :", réponse.status_code)
    afficher("Type :", réponse.headers["Content-Type"])
sauf requests.RequestException comme e:
    afficher("Page inaccessible :", e)`,
    resultat: `Code : 200
Type : text/html; charset=utf-8`,
  },
  base_de_donnees: {
    page: "/docs/guides/base-de-donnees",
    code: `importer sqlite3

base = sqlite3.connect(":memory:")
base.execute("CREATE TABLE notes (nom TEXT, note INTEGER)")
base.executemany("INSERT INTO notes VALUES (?, ?)", [("Awa", 16), ("Boris", 9), ("Chantal", 13)])

requête = "SELECT nom, note FROM notes WHERE note >= ? ORDER BY note DESC"
pour nom, note dans base.execute(requête, (10,)):
    afficher(nom, note)
base.close()`,
    resultat: `Awa 16
Chantal 13`,
  },

  // --- Échanges et limites -------------------------------------------------
  types_recus: {
    page: "/docs/python-echanges",
    code: `importer json
importer numpy comme np

fiche = json.loads('{"n": 3, "prix": 2.5, "ok": true, "vide": null, "notes": [1, 2]}')
pour nom, valeur dans fiche.éléments():
    afficher(nom, ":", type(valeur))

tableau = np.array([1, 2, 3])
afficher(type(tableau), type(np.mean(tableau)), type(décimal(np.mean(tableau))))`,
    resultat: `n : entier
prix : décimal
ok : booléen
vide : rien
notes : liste
ndarray float64 décimal`,
  },
  liste_partagee: {
    page: "/docs/python-echanges",
    code: `depuis bisect importer insort

notes = [9, 12, 17]
avant = notes.copier()
insort(notes, 14)

afficher(notes)
afficher(avant)`,
    resultat: `[9, 12, 14, 17]
[9, 12, 17]`,
  },
  methodes_des_deux: {
    page: "/docs/python-echanges",
    code: `depuis collections importer deque

nom = "awa ndiaye"
afficher(nom.title(), nom.majuscules())

file = deque(["Awa", "Boris"])
file.ajouter("Chantal")
afficher(file.popleft(), longueur(file))`,
    resultat: `Awa Ndiaye AWA NDIAYE
Awa 2`,
  },
  grands_entiers: {
    page: "/docs/python-echanges",
    code: `importer math

afficher(math.factorial(30))
afficher(2 ** 100)`,
    resultat: `265252859812191058636308480000000
1267650600228229401496703205376`,
  },
  erreur_python: {
    page: "/docs/python-echanges",
    code: `importer json

essayer:
    json.loads("{nom: Awa}")
sauf json.JSONDecodeError comme e:
    afficher("Ligne", e.lineno, "colonne", e.colno)

essayer:
    json.loads("")
sauf ErreurValeur comme e:
    afficher("Texte refusé :", e)`,
    resultat: `Ligne 1 colonne 2
Texte refusé : Expecting value: line 1 column 1 (char 0)`,
  },
  erreurs_traduites: {
    page: "/docs/python-echanges",
    code: `importer math
importer operator

essais = [
    fonction(): math.sqrt(-1),
    fonction(): operator.add(1, "a"),
    fonction(): operator.truediv(1, 0),
    fonction(): operator.getitem([1, 2], 9),
    fonction(): math.racine(4),
]
classes = [ErreurValeur, ErreurType, ErreurCalcul, ErreurAccès, ErreurAttribut]

pour essai, classe_erreur dans associer(essais, classes):
    essayer:
        essai()
    sauf classe_erreur comme e:
        afficher(classe_erreur.__name__, ":", e)`,
    resultat: `ErreurValeur : math domain error
ErreurType : unsupported operand type(s) for +: 'int' and 'str'
ErreurCalcul : division by zero
ErreurAccès : list index out of range
ErreurAttribut : module 'math' has no attribute 'racine'`,
  },
  module_introuvable: {
    page: "/docs/python-echanges",
    code: `importer module_qui_manque`,
    resultat: `Erreur d'import : le module « module_qui_manque » est introuvable
  --> module_introuvable.feron, ligne 1, colonne 10
  |
1 | importer module_qui_manque
  |          ^^^^^^^^^^^^^^^^^
  = python : ModuleNotFoundError: No module named 'module_qui_manque'
  = aide : installez la bibliothèque qui le contient : feron installer module_qui_manque`,
  },

  // --- Fichiers ------------------------------------------------------------
  ecrire_puis_lire: {
    page: "/docs/fichiers",
    code: `avec ouvrir("courses.txt", "w") comme f:
    f.write("pain\\nlait\\n")

avec ouvrir("courses.txt", "a") comme f:
    f.write("œufs\\n")

avec ouvrir("courses.txt") comme f:
    pour numéro, ligne dans énumérer(f, 1):
        afficher(numéro, ligne.nettoyer())`,
    resultat: `1 pain
2 lait
3 œufs`,
  },
  fichier_absent: {
    page: "/docs/fichiers",
    code: `essayer:
    avec ouvrir("absent.txt") comme f:
        afficher(f.read())
sauf ErreurFichier comme e:
    afficher("Lecture impossible :", e)`,
    resultat: `Lecture impossible : [Errno 2] No such file or directory: 'absent.txt'`,
  },
  fichier_json: {
    page: "/docs/fichiers",
    code: `importer json

stock = {"pain": 12, "œufs": 30}
avec ouvrir("stock.json", "w") comme f:
    json.dump(stock, f, ensure_ascii=faux, indent=2)

avec ouvrir("stock.json") comme f:
    relu = json.load(f)
afficher(relu["œufs"], relu == stock)`,
    resultat: `30 vrai`,
  },
  fichier_csv: {
    page: "/docs/fichiers",
    code: `importer csv

avec ouvrir("notes.csv", "w", newline="") comme f:
    tableur = csv.writer(f, delimiter=";")
    tableur.writerow(["nom", "note"])
    tableur.writerows([["Awa", 16], ["Boris", 9]])

avec ouvrir("notes.csv", newline="") comme f:
    pour ligne dans csv.DictReader(f, delimiter=";"):
        afficher(ligne["nom"], entier(ligne["note"]) + 1)`,
    resultat: `Awa 17
Boris 10`,
  },
  dossiers: {
    page: "/docs/fichiers",
    code: `depuis pathlib importer Path

dossier = Path("essais")
dossier.mkdir(exist_ok=vrai)
pour nom dans ["b.txt", "a.txt"]:
    (dossier / nom).write_text("bonjour", encoding="utf-8")

pour chemin dans trier(dossier.glob("*.txt")):
    afficher(chemin.name, longueur(chemin.read_text(encoding="utf-8")))`,
    resultat: `a.txt 7
b.txt 7`,
  },

  // --- Asynchrone ----------------------------------------------------------
  cuisine: {
    page: "/docs/asynchrone",
    code: `importer asyncio

asynchrone fonction préparer(plat, durée):
    afficher("début :", plat)
    attendre asyncio.sleep(durée)
    afficher("prêt :", plat)
    retourner plat

asynchrone fonction principal():
    plats = attendre asyncio.gather(préparer("riz", 0.4), préparer("sauce", 0.1))
    afficher(plats)

attendre principal()`,
    resultat: `début : riz
début : sauce
prêt : sauce
prêt : riz
["riz", "sauce"]`,
  },
  delai: {
    page: "/docs/asynchrone",
    code: `importer asyncio

asynchrone fonction réponse_lente():
    attendre asyncio.sleep(5)
    retourner "enfin"

asynchrone fonction principal():
    essayer:
        afficher(attendre asyncio.wait_for(réponse_lente(), timeout=0.2))
    sauf asyncio.TimeoutError:
        afficher("Trop long, on abandonne")

attendre principal()`,
    resultat: `Trop long, on abandonne`,
  },
  guichets: {
    page: "/docs/asynchrone",
    code: `importer asyncio

asynchrone fonction servir(client, guichets):
    avec guichets:
        afficher("au guichet :", client)
        attendre asyncio.sleep(0.1)

asynchrone fonction principal():
    guichets = asyncio.Semaphore(2)
    clients = ["Awa", "Boris", "Chantal", "David"]
    attendre asyncio.gather(*[servir(c, guichets) pour c dans clients])
    afficher("Tous servis")

attendre principal()`,
    resultat: `au guichet : Awa
au guichet : Boris
au guichet : Chantal
au guichet : David
Tous servis`,
  },

  // --- Décorateurs ---------------------------------------------------------
  memoire_python: {
    page: "/docs/decorateurs",
    code: `depuis functools importer lru_cache

@lru_cache(maxsize=rien)
fonction fibonacci(n):
    retourner n si n < 2 sinon fibonacci(n - 1) + fibonacci(n - 2)

afficher(fibonacci(80))`,
    resultat: `23416728348467685`,
  },

  // --- Par domaine ----------------------------------------------------------
  statistiques: {
    page: "/docs/python-exemples",
    code: `importer statistics
depuis collections importer Counter

notes = [12, 15, 9, 17, 12]
afficher("Moyenne :", statistics.mean(notes))
afficher("Médiane :", statistics.median(notes))
afficher("Note la plus fréquente :", Counter(notes).most_common(1))`,
    resultat: `Moyenne : 13
Médiane : 12
Note la plus fréquente : [(12, 2)]`,
  },
  equations: {
    page: "/docs/python-exemples",
    code: `importer numpy comme np

# 2x + y = 11   et   x + 3y = 18
coefficients = np.array([[2, 1], [1, 3]])
résultats = np.array([11, 18])
x, y = np.linalg.solve(coefficients, résultats)
afficher(f"x = {décimal(x):.2f}, y = {décimal(y):.2f}")`,
    resultat: `x = 3.00, y = 5.00`,
  },
  dates: {
    page: "/docs/python-exemples",
    code: `depuis datetime importer date

début = date(2026, 9, 7)
fin = date(2027, 6, 11)
afficher("Durée :", (fin - début).days, "jours")
afficher("Début :", début.strftime("%d/%m/%Y"))`,
    resultat: `Durée : 277 jours
Début : 07/09/2026`,
  },

  // --- Guide : analyser des données -----------------------------------------
  preparer_ventes: {
    page: "/docs/guides/donnees",
    code: `contenu = """date;ville;produit;quantité;prix
2026-01-05;Douala;pain;120;150
2026-01-05;Yaoundé;pain;80;150
2026-01-19;Douala;lait;35;600
2026-02-02;Yaoundé;lait;;600
2026-02-02;Douala;pain;140;150
2026-02-16;Garoua;huile;12;1450
2026-02-16;Garoua;huile;12;1450
"""
avec ouvrir("ventes.csv", "w") comme f:
    f.write(contenu)
afficher("ventes.csv est prêt")`,
    resultat: `ventes.csv est prêt`,
  },
  explorer_ventes: {
    page: "/docs/guides/donnees",
    apres: "preparer_ventes",
    code: `importer pandas comme pd

ventes = pd.read_csv("ventes.csv", sep=";", parse_dates=["date"])
afficher("Lignes et colonnes :", ventes.shape)
afficher(ventes.head(3))
afficher("Valeurs manquantes :")
afficher(ventes.isna().sum())
afficher("Lignes en double :", ventes.duplicated().sum())`,
    resultat: `Lignes et colonnes : (7, 5)
        date    ville produit  quantité  prix
0 2026-01-05   Douala    pain     120.0   150
1 2026-01-05  Yaoundé    pain      80.0   150
2 2026-01-19   Douala    lait      35.0   600
Valeurs manquantes :
date        0
ville       0
produit     0
quantité    1
prix        0
dtype: int64
Lignes en double : 1`,
  },
  nettoyer_ventes: {
    page: "/docs/guides/donnees",
    apres: "preparer_ventes",
    code: `importer pandas comme pd

ventes = pd.read_csv("ventes.csv", sep=";", parse_dates=["date"])
ventes = ventes.drop_duplicates()
ventes = ventes.dropna(subset=["quantité"])
ventes["recette"] = ventes["quantité"] * ventes["prix"]
ventes["mois"] = ventes["date"].dt.month

ventes.to_csv("ventes_propres.csv", sep=";", index=faux)
afficher(longueur(ventes), "lignes gardées")`,
    resultat: `5 lignes gardées`,
  },
  resumer_ventes: {
    page: "/docs/guides/donnees",
    apres: "nettoyer_ventes",
    code: `importer pandas comme pd

ventes = pd.read_csv("ventes_propres.csv", sep=";")

par_ville = ventes.groupby("ville")["recette"].sum().sort_values(ascending=faux)
pour ville, recette dans par_ville.items():
    afficher(f"{ville:<10}{décimal(recette):>10.0f} F")

afficher(ventes.pivot_table(index="ville", columns="mois", values="recette", aggfunc="sum", fill_value=0))`,
    resultat: `Douala         60000 F
Garoua         17400 F
Yaoundé        12000 F
mois           1        2
ville                    
Douala   39000.0  21000.0
Garoua       0.0  17400.0
Yaoundé  12000.0      0.0`,
  },

  // --- Guide : tracer un graphique ------------------------------------------
  deux_courbes: {
    page: "/docs/guides/graphiques",
    code: `importer matplotlib
matplotlib.use("Agg")
importer matplotlib.pyplot comme plt
importer numpy comme np

x = np.linspace(0, 10, 200)
figure, axes = plt.subplots(figsize=(8, 4))
axes.plot(x, np.sin(x), label="sinus")
axes.plot(x, np.cos(x), label="cosinus", linestyle="--")
axes.set_xlabel("x")
axes.set_ylabel("valeur")
axes.legend(loc="lower left")
figure.savefig("courbes.png", dpi=150)
afficher("Image enregistrée : courbes.png")`,
    resultat: `Image enregistrée : courbes.png`,
  },
  quatre_vues: {
    page: "/docs/guides/graphiques",
    code: `importer matplotlib
matplotlib.use("Agg")
importer matplotlib.pyplot comme plt

parts = {"pain": 45, "lait": 30, "huile": 25}
notes = [7, 9, 10, 11, 12, 12, 13, 14, 15, 17]

figure, (gauche, droite) = plt.subplots(1, 2, figsize=(9, 4))
gauche.pie(parts.valeurs(), labels=parts.clés(), autopct="%d%%")
gauche.set_title("Part des ventes")
droite.hist(notes, bins=5, edgecolor="white")
droite.set_title("Répartition des notes")
figure.tight_layout()
figure.savefig("vues.png")
afficher("Image enregistrée : vues.png")`,
    resultat: `Image enregistrée : vues.png`,
  },

  // --- Guide : créer un site web --------------------------------------------
  carnet_web: {
    page: "/docs/guides/site-web",
    code: `depuis flask importer Flask, redirect, render_template_string, request

app = Flask(__name__)
messages = []

PAGE = """
<!doctype html>
<html lang="fr">
<title>Livre d'or</title>
<h1>Livre d'or</h1>
<form method="post">
  <input name="message" aria-label="Message" required>
  <button>Publier</button>
</form>
<ul>{% for m in messages %}<li>{{ m }}</li>{% endfor %}</ul>
</html>
"""

@app.route("/", methods=["GET", "POST"])
fonction livre():
    si request.method == "POST":
        message = request.form["message"].nettoyer()
        si message:
            messages.ajouter(message)
        retourner redirect("/")
    retourner render_template_string(PAGE, messages=messages)

si __name__ == "__main__":
    app.run(port=5000)`,
  },
  essai_carnet_web: {
    page: "/docs/guides/site-web",
    apres: "carnet_web",
    code: `depuis carnet_web importer app

client = app.test_client()
client.post("/", data={"message": "Bravo <b>à tous</b>"})
page = client.get("/").get_data(as_text=vrai)

afficher("Message publié :", "Bravo" dans page)
afficher("Balises neutralisées :", "&lt;b&gt;" dans page)`,
    resultat: `Message publié : vrai
Balises neutralisées : vrai`,
  },

  // --- Guide : automatiser des fichiers -------------------------------------
  ranger_dossier: {
    page: "/docs/guides/fichiers",
    code: `importer tempfile
depuis pathlib importer Path

DOSSIERS = {".jpg": "Images", ".png": "Images", ".pdf": "Documents", ".mp3": "Musique"}

fonction ranger(dossier):
    pour fichier dans trier(dossier.iterdir()):
        si non fichier.is_file():
            continuer
        destination = dossier / DOSSIERS.obtenir(fichier.suffix.lower(), "Autres")
        destination.mkdir(exist_ok=vrai)
        cible = destination / fichier.name
        si cible.exists():
            afficher("déjà présent :", fichier.name)
            continuer
        fichier.rename(cible)
        afficher(fichier.name, "->", destination.name)

# Un dossier d'essai, supprimé à la fin du bloc.
avec tempfile.TemporaryDirectory() comme essai:
    pour nom dans ["plage.JPG", "cv.pdf", "chanson.mp3", "notes.txt"]:
        (Path(essai) / nom).write_text("")
    ranger(Path(essai))`,
    resultat: `chanson.mp3 -> Musique
cv.pdf -> Documents
notes.txt -> Autres
plage.JPG -> Images`,
  },
  sauvegarder: {
    page: "/docs/guides/fichiers",
    code: `importer shutil
importer tempfile
importer zipfile
depuis pathlib importer Path

avec tempfile.TemporaryDirectory() comme racine:
    projet = Path(racine) / "projet"
    projet.mkdir()
    (projet / "principal.feron").write_text("afficher(1)", encoding="utf-8")
    (projet / "notes.txt").write_text("à faire", encoding="utf-8")

    archive = shutil.make_archive(Path(racine) / "sauvegarde", "zip", projet)
    avec zipfile.ZipFile(archive) comme z:
        afficher(trier([n pour n dans z.namelist() si non n.finit_par("/")]))`,
    resultat: `["notes.txt", "principal.feron"]`,
  },
  remplacer_partout: {
    page: "/docs/guides/fichiers",
    code: `importer tempfile
depuis pathlib importer Path

fonction remplacer_dans(dossier, ancien, nouveau):
    changés = 0
    pour chemin dans trier(dossier.rglob("*.txt")):
        contenu = chemin.read_text(encoding="utf-8")
        nombre = contenu.compter(ancien)
        si nombre:
            chemin.write_text(contenu.remplacer(ancien, nouveau), encoding="utf-8")
            afficher(chemin.name, ":", nombre, "remplacement(s)")
            changés += 1
    retourner changés

avec tempfile.TemporaryDirectory() comme essai:
    (Path(essai) / "a.txt").write_text("rentrée 2026, année 2026", encoding="utf-8")
    (Path(essai) / "b.txt").write_text("rien à changer", encoding="utf-8")
    afficher("Fichiers modifiés :", remplacer_dans(Path(essai), "2026", "2027"))`,
    resultat: `a.txt : 2 remplacement(s)
Fichiers modifiés : 1`,
  },

  // --- Guide : interroger une base ------------------------------------------
  creer_base: {
    page: "/docs/guides/base-de-donnees",
    code: `importer sqlite3

base = sqlite3.connect("boutique.db")
base.executescript("""
    DROP TABLE IF EXISTS ventes;
    DROP TABLE IF EXISTS produits;
    CREATE TABLE produits (id INTEGER PRIMARY KEY, nom TEXT UNIQUE, prix INTEGER);
    CREATE TABLE ventes (produit INTEGER REFERENCES produits(id), quantité INTEGER);
""")

produits = [(1, "pain", 150), (2, "lait", 600), (3, "huile", 1450)]
ventes = [(1, 12), (2, 3), (1, 8), (3, 2)]
avec base:
    base.executemany("INSERT INTO produits VALUES (?, ?, ?)", produits)
    base.executemany("INSERT INTO ventes VALUES (?, ?)", ventes)
base.close()
afficher("boutique.db est prête")`,
    resultat: `boutique.db est prête`,
  },
  interroger_base: {
    page: "/docs/guides/base-de-donnees",
    apres: "creer_base",
    code: `importer sqlite3

base = sqlite3.connect("boutique.db")
base.row_factory = sqlite3.Row

requête = """
    SELECT nom, SUM(quantité) AS vendus, SUM(quantité * prix) AS recette
    FROM ventes JOIN produits ON produits.id = ventes.produit
    GROUP BY nom
    HAVING recette >= ?
    ORDER BY recette DESC
"""
pour ligne dans base.execute(requête, (2000,)):
    afficher(f"{ligne['nom']:<8}{ligne['vendus']:>4}{ligne['recette']:>8} F")
base.close()`,
    resultat: `pain      20    3000 F
huile      2    2900 F`,
  },
  annuler_transaction: {
    page: "/docs/guides/base-de-donnees",
    apres: "creer_base",
    code: `importer sqlite3

base = sqlite3.connect("boutique.db")
avant = base.execute("SELECT COUNT(*) FROM produits").fetchone()[0]

essayer:
    avec base:
        base.execute("INSERT INTO produits VALUES (4, 'riz', 900)")
        base.execute("INSERT INTO produits VALUES (5, 'pain', 200)")
sauf sqlite3.IntegrityError comme e:
    afficher("Refusé :", e)

après = base.execute("SELECT COUNT(*) FROM produits").fetchone()[0]
afficher("Aucun ajout :", avant == après)
base.close()`,
    resultat: `Refusé : UNIQUE constraint failed: produits.nom
Aucun ajout : vrai`,
  },

  // --- Guide : apprentissage automatique ------------------------------------
  droite_numpy: {
    page: "/docs/guides/apprentissage-automatique",
    code: `importer numpy comme np

# La règle à retrouver : y = 3x + 2
x = np.linspace(0, 1, 20)
y = 3 * x + 2

pente, départ = 0.0, 0.0
pour tour dans intervalle(2000):
    écart = pente * x + départ - y
    pente -= 0.5 * décimal(np.mean(écart * x))
    départ -= 0.5 * décimal(np.mean(écart))

afficher(f"y = {pente:.2f}x + {départ:.2f}")`,
    resultat: `y = 3.00x + 2.00`,
  },
  gradient_tensorflow: {
    page: "/docs/guides/apprentissage-automatique",
    code: `importer os
os.environ["TF_CPP_MIN_LOG_LEVEL"] = "2"
importer tensorflow comme tf

x = tf.Variable(3.0)
avec tf.GradientTape() comme ruban:
    y = x * x + 2 * x
pente = ruban.gradient(y, x)
afficher("Pente en 3 :", décimal(pente))`,
    resultat: `Pente en 3 : 8.0`,
  },
  reseau_tensorflow: {
    page: "/docs/guides/apprentissage-automatique",
    code: `importer os
os.environ["TF_CPP_MIN_LOG_LEVEL"] = "2"
importer numpy comme np
importer tensorflow comme tf

tf.keras.utils.set_random_seed(1)

# La règle à retrouver : y = 3x + 2
x = np.linspace(0, 1, 20, dtype="float32").reshape(-1, 1)
y = 3 * x + 2

modèle = tf.keras.Sequential([
    tf.keras.Input(shape=(1,)),
    tf.keras.layers.Dense(1),
])
modèle.compile(optimizer=tf.keras.optimizers.SGD(learning_rate=0.5), loss="mse")
modèle.fit(x, y, epochs=300, verbose=0)

prédiction = modèle.predict(np.array([[2.0]], dtype="float32"), verbose=0)
afficher(f"Pour x = 2, le modèle propose {décimal(prédiction[0][0]):.1f}")`,
    resultat: `Pour x = 2, le modèle propose 8.0`,
  },
});
