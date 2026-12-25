"""Installe des bibliothèques de pypi.org avec Feron et s'en sert.

Chaque ligne donne le nom à installer et un court programme Feron, avec ce
qu'il doit afficher. Tout est installé par « feron installer », dans un projet
temporaire. Rien n'est caché : une bibliothèque qui échoue est nommée.

    python outils/essayer_pypi.py [--hors-ligne] [noms...]

« --hors-ligne » n'essaie que les commandes, avec une bibliothèque fabriquée
sur place.
"""

import os
import subprocess
import sys
import tempfile
import time
import zipfile
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
FERON = RACINE / "target" / "feron" / ("feron.exe" if os.name == "nt" else "feron")

# Une bibliothèque, un programme, sa sortie.
ESSAIS = [
    # Web et réseau
    ("requests", 'importer requests\nr = requests.Request("GET", "http://a.org", params={"q": "é"}).prepare()\nafficher(r.url)', "http://a.org/?q=%C3%A9"),
    ("flask", 'depuis flask importer Flask\napp = Flask("a")\n@app.route("/")\nfonction accueil():\n    renvoyer "bonjour"\nafficher(app.test_client().get("/").text)', "bonjour"),
    ("django", 'importer django\ndepuis django.utils.text importer slugify\nafficher(slugify("Un Titre Simple"))', "un-titre-simple"),
    ("fastapi", 'depuis fastapi importer FastAPI\napp = FastAPI(title="Stock")\nafficher(app.openapi()["info"]["title"])', "Stock"),
    ("httpx", 'importer httpx\nafficher(httpx.URL("https://a.org/b?c=1").path)', "/b"),
    ("aiohttp", 'importer aiohttp\nafficher(aiohttp.ClientTimeout(total=5).total)', "5"),
    ("beautifulsoup4", 'depuis bs4 importer BeautifulSoup\nafficher(BeautifulSoup("<p>Un <b>mot</b></p>", "html.parser").p.get_text())', "Un mot"),
    ("lxml", 'depuis lxml importer etree\nafficher(etree.fromstring("<a><b>1</b></a>").findtext("b"))', "1"),
    ("jinja2", 'depuis jinja2 importer Template\nafficher(Template("Bonjour {{ nom }}").render(nom="Awa"))', "Bonjour Awa"),
    ("websockets", 'importer websockets\nafficher(longueur(websockets.__version__) > 0)', "vrai"),
    # Données et calcul
    ("numpy", 'importer numpy comme np\nafficher(entier((np.array([1, 2, 3]) * 2).sum()))', "12"),
    ("pandas", 'importer pandas comme pd\nt = pd.DataFrame({"v": ["a", "b", "a"], "n": [1, 2, 3]})\nafficher(entier(t.groupby("v")["n"].sum()["a"]))', "4"),
    ("polars", 'importer polars comme pl\nafficher(pl.DataFrame({"n": [1, 2, 3]})["n"].sum())', "6"),
    ("scipy", 'depuis scipy importer optimize\nafficher(arrondir(optimize.brentq(fonction(x): x ** 2 - 4, 0, 5), 6))', "2.0"),
    ("sympy", 'importer sympy\nx = sympy.symbols("x")\nafficher(texte(sympy.expand((x + 1) ** 2)))', "x**2 + 2*x + 1"),
    ("networkx", 'importer networkx comme nx\ng = nx.Graph([(1, 2), (2, 3)])\nafficher(nx.shortest_path(g, 1, 3))', "[1, 2, 3]"),
    ("pyarrow", 'importer pyarrow comme pa\nafficher(pa.table({"n": [1, 2]}).num_rows)', "2"),
    ("statsmodels", 'importer numpy comme np\ndepuis statsmodels.api importer OLS\nafficher(arrondir(décimal(OLS(np.array([2.0, 4.0, 6.0]), np.array([1.0, 2.0, 3.0])).fit().params[0]), 6))', "2.0"),
    # Images et graphiques
    ("pillow", 'depuis PIL importer Image\nafficher(Image.new("RGB", (4, 3)).size)', "(4, 3)"),
    ("matplotlib", 'importer matplotlib\nmatplotlib.use("Agg")\nimporter matplotlib.pyplot comme plt\nafficher(longueur(plt.plot([1, 2, 3])))', "1"),
    ("seaborn", 'importer seaborn\nafficher(longueur(seaborn.color_palette("deep")))', "10"),
    ("plotly", 'importer plotly.graph_objects comme go\nafficher(longueur(go.Figure(go.Bar(y=[1, 2])).data))', "1"),
    ("opencv-python", 'importer cv2\nimporter numpy comme np\nafficher(cv2.resize(np.zeros([4, 4], dtype="uint8"), (2, 2)).shape)', "(2, 2)"),
    ("scikit-image", 'importer numpy comme np\ndepuis skimage importer transform\nafficher(transform.resize(np.zeros([4, 4]), (2, 2)).shape)', "(2, 2)"),
    # Fichiers et documents
    ("openpyxl", 'importer openpyxl\nc = openpyxl.Workbook()\nc.active["A1"] = 5\nafficher(c.active["A1"].value)', "5"),
    ("python-docx", 'importer docx\nd = docx.Document()\nd.add_paragraph("Bonjour")\nafficher(d.paragraphs[0].text)', "Bonjour"),
    ("reportlab", 'importer io\ndepuis reportlab.pdfgen importer canvas\ns = io.BytesIO()\nc = canvas.Canvas(s)\nc.drawString(10, 10, "a")\nc.save()\nafficher(s.getvalue().startswith("%PDF".encode()))', "vrai"),
    ("pypdf", 'depuis pypdf importer PdfWriter\np = PdfWriter()\np.add_blank_page(width=10, height=10)\nafficher(longueur(p.pages))', "1"),
    ("pyyaml", 'importer yaml\nafficher(yaml.safe_load("a: [1, 2]"))', '{"a": [1, 2]}'),
    ("python-dotenv", 'importer io\ndepuis dotenv importer dotenv_values\nafficher(dotenv_values(stream=io.StringIO("A=1"))["A"])', "1"),
    # Bases de données
    ("sqlalchemy", 'depuis sqlalchemy importer create_engine, text\navec create_engine("sqlite://").connect() comme c:\n    afficher(c.execute(text("select 1 + 1")).scalar())', "2"),
    ("psycopg2-binary", 'importer psycopg2\nafficher(psycopg2.paramstyle)', "pyformat"),
    ("pymongo", 'depuis bson importer ObjectId\nafficher(longueur(texte(ObjectId())))', "24"),
    ("redis", 'importer redis\nafficher(redis.Redis(host="h", port=1).connection_pool.connection_kwargs["host"])', "h"),
    # Outils
    ("python-can", 'importer can\nafficher(can.Message(arbitration_id=1, data=[1, 2, 3]).dlc)', "3"),
    ("pydantic", 'depuis pydantic importer TypeAdapter\nimporter builtins\nafficher(TypeAdapter(builtins.int).validate_python("5"))', "5"),
    ("cryptography", 'depuis cryptography.fernet importer Fernet\nf = Fernet(Fernet.generate_key())\nafficher(f.decrypt(f.encrypt("a".encode())).decode())', "a"),
    ("python-dateutil", 'depuis dateutil importer parser\nafficher(parser.parse("2026-12-25").year)', "2026"),
    ("rich", 'depuis rich.text importer Text\nafficher(Text.from_markup("[bold]a[/bold]").plain)', "a"),
    # Apprentissage automatique
    ("scikit-learn", 'depuis sklearn.linear_model importer LinearRegression\nm = LinearRegression().fit([[1], [2]], [2, 4])\nafficher(arrondir(décimal(m.predict([[3]])[0]), 6))', "6.0"),
    ("torch", 'importer torch\nafficher(torch.tensor([1.0, 2.0]).sum().item())', "3.0"),
    ("tensorflow", 'importer tensorflow comme tf\nafficher(entier(tf.reduce_sum(tf.constant([1, 2, 3]))))', "6"),
    ("keras", 'importer os\nos.environ["KERAS_BACKEND"] = "torch"\nimporter keras\nafficher(keras.layers.Dense(3).units)', "3"),
    ("xgboost", 'importer numpy comme np\nimporter xgboost\nafficher(xgboost.DMatrix(np.zeros([4, 2])).num_row())', "4"),
    ("lightgbm", 'importer numpy comme np\nimporter lightgbm\nd = lightgbm.Dataset(np.zeros([4, 2]), label=[0, 1, 0, 1])\nafficher(d.construct().num_data())', "4"),
    ("onnxruntime", 'importer onnxruntime\nafficher("CPUExecutionProvider" dans onnxruntime.get_available_providers())', "vrai"),
    ("nltk", 'depuis nltk.stem.snowball importer SnowballStemmer\nafficher(SnowballStemmer("french").stem("maisons"))', "maison"),
    ("spacy", 'importer spacy\nafficher(longueur(spacy.blank("fr")("Bonjour tout le monde")))', "4"),
    ("tokenizers", 'depuis tokenizers importer Tokenizer, models\nafficher(Tokenizer(models.WordLevel({"a": 0}, unk_token="a")).get_vocab_size())', "1"),
    ("huggingface-hub", 'depuis huggingface_hub importer hf_hub_url\nafficher(hf_hub_url("a/b", "c.txt").endswith("a/b/resolve/main/c.txt"))', "vrai"),
    ("anthropic", 'depuis anthropic importer Anthropic\nafficher(texte(Anthropic(api_key="essai").base_url).startswith("https://"))', "vrai"),
    ("openai", 'depuis openai importer OpenAI\nafficher(texte(OpenAI(api_key="essai").base_url).startswith("https://"))', "vrai"),
    ("langchain-core", 'depuis langchain_core.prompts importer PromptTemplate\nafficher(PromptTemplate.from_template("Bonjour {nom}").format(nom="Awa"))', "Bonjour Awa"),
    ("gradio", 'importer gradio\nafficher(gradio.Textbox(label="Nom").label)', "Nom"),
    ("transformers", 'depuis transformers importer BertConfig\nafficher(BertConfig(hidden_size=24).hidden_size)', "24"),
]  # fmt: skip


def feron(projet, *arguments, **environnement):
    fait = subprocess.run(
        [FERON, *arguments],
        cwd=projet,
        env={**os.environ, "PYTHONIOENCODING": "utf-8", "TF_CPP_MIN_LOG_LEVEL": "3", **environnement},
        stdin=subprocess.DEVNULL,
        capture_output=True,
        timeout=1200,
    )
    lire = lambda octets: octets.decode("utf-8", "replace").replace("\r\n", "\n")
    return fait.returncode, lire(fait.stdout), lire(fait.stderr)


def fabriquer(dossier, version):
    """Une petite bibliothèque, au format que pip installe sans réseau."""
    infos = f"feron_essai-{version}.dist-info"
    with zipfile.ZipFile(dossier / f"feron_essai-{version}-py3-none-any.whl", "w") as archive:
        archive.writestr("feron_essai.py", f"VERSION = '{version}'\n")
        archive.writestr(f"{infos}/METADATA", f"Metadata-Version: 2.1\nName: feron-essai\nVersion: {version}\n")
        archive.writestr(f"{infos}/WHEEL", "Wheel-Version: 1.0\nGenerator: essai\nRoot-Is-Purelib: true\nTag: py3-none-any\n")
        archive.writestr(f"{infos}/RECORD", "")


def commandes(projet, depot):
    """Installer, lister, actualiser et désinstaller, sans réseau."""
    reglages = {"PIP_NO_INDEX": "1", "PIP_FIND_LINKS": str(depot)}
    programme = projet / "essai.fe"
    programme.write_text("importer feron_essai\nafficher(feron_essai.VERSION)\n", encoding="utf-8")

    def attendre(vrai, quoi, resultat):
        if not vrai:
            raise SystemExit(f"commandes : {quoi}\n{resultat}")

    fabriquer(depot, "1.0")
    r = feron(projet, "installer", "feron-essai", **reglages)
    attendre(r[0] == 0, "installer échoue", r)
    r = feron(projet, "essai.fe")
    attendre(r[1] == "1.0\n", "la bibliothèque installée ne s'importe pas", r)
    r = feron(projet, "lister")
    attendre("feron-essai 1.0" in r[1].replace("_", "-"), "lister ne la montre pas", r)
    r = feron(projet, "pip", "show", "feron-essai")
    attendre(r[0] == 0 and "Version: 1.0" in r[1], "feron pip ne transmet pas", r)
    fabriquer(depot, "2.0")
    r = feron(projet, "actualiser", **reglages)
    attendre(r[0] == 0 and feron(projet, "essai.fe")[1] == "2.0\n", "actualiser garde l'ancienne", r)
    r = feron(projet, "installer", "PIL", **reglages)
    attendre(r[0] != 0 and "feron installer pillow" in r[2], "l'aide sur le nom manque", r)
    r = feron(projet, "désinstaller", "absente")
    attendre(r[0] != 0 and "n'est pas dans ce projet" in r[2], "une absente est retirée", r)
    r = feron(projet, "désinstaller", "feron-essai")
    attendre(r[0] == 0, "désinstaller échoue", r)
    liste = (projet / "dependances.txt").read_text(encoding="utf-8")
    attendre("feron" not in liste, "désinstaller la laisse dans la liste", liste)
    r = feron(projet, "essai.fe")
    attendre(r[0] != 0 and "introuvable" in r[2], "elle s'importe encore", r)
    print("commandes : installer, lister, actualiser et désinstaller, réussi", flush=True)


def essayer(projet, nom, source, attendu):
    """La raison de l'échec, ou rien."""
    code, sortie, erreurs = feron(projet, "installer", nom)
    if code:
        return "installation : " + (erreurs.strip().splitlines() or sortie.splitlines() or ["?"])[0]
    programme = projet / "essai.fe"
    programme.write_text(source + "\n", encoding="utf-8")
    code, sortie, erreurs = feron(projet, "essai.fe")
    if code or sortie.strip() != attendu:
        return f"programme : code {code}, attendu {attendu!r}\n" + (sortie + erreurs)[-1500:]
    return None


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    noms = [a for a in sys.argv[1:] if a != "--hors-ligne"]
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as dossier:
        projet, depot = Path(dossier, "projet"), Path(dossier, "depot")
        projet.mkdir()
        depot.mkdir()
        commandes(projet, depot)
        if "--hors-ligne" in sys.argv:
            return 0
        choisis = [e for e in ESSAIS if not noms or e[0] in noms]
        echecs = []
        for nom, source, attendu in choisis:
            debut = time.monotonic()
            raison = essayer(projet, nom, source, attendu)
            print(f"{'échec  ' if raison else 'réussi '} {nom} ({time.monotonic() - debut:.0f} s)", flush=True)
            if raison:
                echecs.append(nom)
                print("    " + raison.replace("\n", "\n    "), flush=True)
    print(f"{len(choisis) - len(echecs)} bibliothèques réussies sur {len(choisis)}")
    if echecs:
        print("Échecs : " + ", ".join(echecs))
    return 1 if echecs else 0


if __name__ == "__main__":
    sys.exit(main())
