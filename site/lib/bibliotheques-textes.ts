/**
 * Ce qui s'écrit à la main pour la page des bibliothèques. Le reste, soit le
 * domaine, le module importé, l'exemple et sa sortie, vient de
 * feron/outils/bibliotheques_essayees.py par « node scripts/bibliotheques.mjs ».
 */

/**
 * À passer à `true` quand l'essai est terminé sous Windows, Linux et macOS.
 * D'ici là, aucune bibliothèque n'est dite approuvée.
 */
export const ESSAI_TERMINE: boolean = true;

/**
 * Celles qui ont échoué sur un des trois systèmes, avec la raison montrée dans
 * leur fiche. Elles restent dans la liste, sans être comptées comme approuvées.
 */
export const EXCEPTIONS: Record<string, string> = {
  lightgbm:
    "Essayée avec succès sous Windows et Linux. Sous macOS, elle ne marche pas telle quelle : elle demande `libomp`, à installer à part avec `brew install libomp`.",
};

/** Une limite à connaître, pour une bibliothèque approuvée. */
export const REMARQUES: Record<string, string> = {
  gensim: "Elle n'est pas encore disponible pour Python 3.14.",
};

/** Licences qui engagent la personne qui distribue son programme. */
export const LICENCES: Record<string, string> = {
  ultralytics: "Licence AGPL, ou licence commerciale vendue par ses auteurs.",
  pymupdf: "Licence AGPL, ou licence commerciale vendue par ses auteurs.",
  scapy: "Licence GPL.",
  mutagen: "Licence GPL.",
};

/** Elles demandent un service, un compte ou un matériel que l'essai n'emploie pas. */
export const A_RELIER = new Set(
  `google-genai mistralai ollama litellm openai anthropic openai-agents
  psycopg2-binary pymysql oracledb pymongo redis elasticsearch neo4j influxdb-client
  pyserial pymodbus paho-mqtt bleak python-can asyncua python-snap7 pyvisa
  paramiko netmiko ldap3 selenium playwright
  boto3 google-cloud-storage azure-storage-blob docker kubernetes celery pika kafka-python
  stripe yfinance ccxt python-telegram-bot discord-py twilio slack-sdk gtts`.split(/\s+/),
);

/** Une autre bibliothèque dont l'exemple a besoin, et qui ne vient pas avec elle. */
export const AVEC: Record<string, string> = {
  keras: "torch",
  safetensors: "numpy",
  einops: "numpy",
  pandera: "pandas",
  "great-tables": "pandas",
};

/** À quoi sert chacune, en une phrase. */
export const ROLES: Record<string, string> = Object.fromEntries(
  `
scikit-learn = Classer, regrouper et prévoir à partir d'exemples. Un bon point de départ.
xgboost = Prévoir à partir d'un tableau de données, avec de nombreux arbres de décision.
lightgbm = Prévoir à partir de grands tableaux, avec des arbres de décision.
catboost = Prévoir avec des arbres de décision, même quand des colonnes contiennent des mots.
optuna = Chercher les bons réglages d'un modèle, par essais successifs.
shap = Expliquer une prévision : quelle donnée a pesé, et combien.
imbalanced-learn = Apprendre quand une catégorie est beaucoup plus rare que les autres.
umap-learn = Réduire des données à deux ou trois dimensions, pour les dessiner.
statsforecast = Prévoir la suite d'une série, comme des ventes par mois.
gymnasium = Fournir des environnements où un programme apprend par essais et récompenses.
mlflow = Garder la trace des essais d'un modèle : réglages, mesures et résultats.
torch = Construire et entraîner des réseaux de neurones, avec PyTorch.
tensorflow = Construire et entraîner des réseaux de neurones, avec Keras.
keras = Décrire un réseau couche par couche. Il lui faut un moteur : PyTorch ici, TensorFlow convient aussi.
jax = Calculer sur des tableaux et obtenir les dérivées d'une fonction.
flax = Décrire des réseaux de neurones pour JAX.
torchvision = Ajouter à PyTorch des modèles et des outils pour les images.
timm = Employer des modèles d'images déjà définis, avec PyTorch.
safetensors = Enregistrer et relire les poids d'un modèle, sans exécuter de code.
accelerate = Exécuter un entraînement PyTorch sur un ou plusieurs processeurs ou cartes graphiques.
einops = Réorganiser les dimensions d'un tableau avec une notation lisible.
onnxruntime = Exécuter un modèle déjà entraîné, enregistré au format ONNX.
peft = Adapter un grand modèle en n'entraînant qu'une petite partie de ses poids.
stable-baselines3 = Entraîner un programme par essais et récompenses, avec des algorithmes prêts.
transformers = Employer des modèles déjà entraînés, pour le texte par exemple.
tokenizers = Découper un texte en morceaux, comme le demandent les modèles de langue.
huggingface-hub = Télécharger des modèles et des données depuis le site Hugging Face.
sentence-transformers = Comparer des phrases selon leur sens.
datasets = Charger et préparer des jeux de données pour l'apprentissage.
sentencepiece = Découper un texte en morceaux appris sur des exemples.
spacy = Découper et analyser un texte, en français aussi.
nltk = Étudier les mots d'un texte : les découper, les compter, trouver leur racine.
gensim = Trouver les thèmes de nombreux textes et comparer des mots.
textblob = Analyser simplement un texte, surtout en anglais.
faiss-cpu = Chercher vite les vecteurs les plus proches parmi beaucoup d'autres.
chromadb = Ranger des textes et retrouver les plus proches d'une question.
qdrant-client = Ranger des vecteurs et les chercher, en mémoire ou dans un serveur Qdrant.
anthropic = Envoyer une question à un modèle Claude et recevoir sa réponse.
openai = Envoyer une question à un modèle d'OpenAI et recevoir sa réponse.
google-genai = Envoyer une question à un modèle Gemini de Google et recevoir sa réponse.
mistralai = Envoyer une question à un modèle de Mistral AI et recevoir sa réponse.
ollama = Parler à un modèle installé sur votre ordinateur avec Ollama.
litellm = Parler aux modèles de plusieurs fournisseurs avec le même code.
langchain-core = Préparer des questions à partir d'un modèle de phrase, et enchaîner des étapes.
langgraph = Décrire un agent comme une suite d'étapes reliées entre elles.
llama-index-core = Interroger vos propres documents avec un modèle de langue.
openai-agents = Créer des agents qui emploient des outils, avec les modèles d'OpenAI.
smolagents = Créer des agents en peu de lignes, avec des outils à leur donner.
mcp = Relier un modèle à des outils et à des données, par le protocole MCP.
gradio = Créer une page avec des champs et des boutons, pour essayer un modèle dans un navigateur.
streamlit = Montrer des données et des modèles dans une page web interactive.
ultralytics = Repérer des objets dans une image ou une vidéo, avec les modèles YOLO.
diffusers = Créer des images avec des modèles de diffusion.
mediapipe = Repérer un visage, une main ou une posture dans une image.
faster-whisper = Transcrire une voix enregistrée en texte.
librosa = Analyser un son ou une musique : hauteur, rythme, spectre.
soundfile = Lire et écrire des fichiers de son.
requests = Appeler une page ou un service web et lire sa réponse.
httpx = Appeler des services web, un par un ou plusieurs en même temps.
aiohttp = Écrire des clients et des serveurs web asynchrones.
flask = Créer un site ou un service web, page par page.
django = Construire un site complet, avec ses comptes, ses formulaires et sa base de données.
fastapi = Créer un service web qui vérifie ce qu'il reçoit et écrit sa documentation.
starlette = Construire un service web asynchrone à partir d'éléments simples.
uvicorn = Servir une application web asynchrone, comme celles de FastAPI.
falcon = Créer des services web, avec peu d'éléments.
tornado = Servir des pages et garder de nombreuses liaisons ouvertes.
sanic = Créer un site ou un service web asynchrone, avec son serveur.
djangorestframework = Ajouter un service web à un site Django.
flask-cors = Autoriser un autre site à appeler votre service Flask.
strawberry-graphql = Créer un service GraphQL à partir de vos classes.
grpcio = Faire communiquer des programmes à distance, par gRPC.
websockets = Garder une liaison ouverte entre deux programmes, pour une discussion par exemple.
python-socketio = Échanger des messages en direct avec des pages web, par Socket.IO.
pyjwt = Créer et vérifier des jetons JWT, pour reconnaître une personne connectée.
authlib = Ajouter une connexion par un autre service, avec OAuth.
beautifulsoup4 = Extraire des informations d'une page web.
lxml = Lire et écrire des documents XML et HTML.
jinja2 = Remplir un modèle de page ou de lettre avec vos données.
scrapy = Parcourir un site et en recueillir les données.
selenium = Piloter un navigateur, pour tester un site par exemple.
playwright = Piloter un navigateur. Ses navigateurs s'installent en plus.
trafilatura = Extraire le texte principal d'une page web.
feedparser = Lire les flux RSS et Atom d'un site.
markdown = Transformer un texte Markdown en HTML.
numpy = Calculer sur de grands tableaux de nombres.
pandas = Trier, filtrer et regrouper des données rangées en colonnes.
polars = Analyser des tableaux de données, sur plusieurs cœurs.
scipy = Résoudre des équations, optimiser, intégrer, traiter un signal.
sympy = Faire du calcul littéral : développer, dériver, résoudre avec des lettres.
networkx = Étudier un réseau de points et de liens, et y chercher un chemin.
pyarrow = Lire et échanger de grands tableaux, dans des fichiers Parquet par exemple.
statsmodels = Ajuster des modèles statistiques et tester des hypothèses.
duckdb = Interroger des fichiers de données en SQL, sans serveur.
dask = Calculer sur des données trop grandes pour la mémoire, par morceaux.
xarray = Calculer sur des tableaux dont les dimensions ont un nom, comme le temps ou la latitude.
h5py = Lire et écrire des fichiers HDF5, faits pour de grandes mesures.
numba = Compiler des fonctions de calcul écrites en Python.
pandera = Vérifier qu'un tableau de données a les colonnes et les valeurs attendues.
great-tables = Mettre en forme des tableaux à publier.
faker = Inventer des noms, des adresses et des dates, pour essayer un programme.
astropy = Calculer en astronomie : unités, coordonnées, fichiers d'images.
biopython = Étudier des séquences d'ADN et de protéines.
rdkit = Décrire et comparer des molécules.
pint = Calculer avec des unités et les convertir.
uncertainties = Calculer avec des mesures et leur incertitude.
lmfit = Ajuster une courbe à des mesures.
cvxpy = Résoudre des problèmes d'optimisation convexe, écrits comme en mathématiques.
pulp = Résoudre des problèmes d'optimisation linéaire, comme un plan de production.
ortools = Organiser des tournées, des plannings et des affectations.
simpy = Simuler une file d'attente, un atelier ou un trafic.
qiskit = Écrire et simuler des circuits quantiques.
pymc = Estimer des probabilités avec des modèles bayésiens.
coolprop = Connaître les propriétés de l'eau, de l'air et d'autres fluides.
skyfield = Calculer la position des planètes, des étoiles et des satellites.
pvlib = Estimer ce que produit une installation solaire.
pandapower = Étudier un réseau électrique.
pydicom = Lire et écrire des images médicales DICOM.
nibabel = Lire des images du cerveau, aux formats NIfTI et voisins.
simpleitk = Traiter des images médicales en deux ou trois dimensions.
mne = Analyser des signaux du cerveau, comme un électroencéphalogramme.
lifelines = Étudier des durées de survie.
shapely = Calculer sur des formes : surface, distance, intersection.
geopandas = Employer des données géographiques comme un tableau.
pyproj = Convertir des coordonnées d'un système à un autre.
rasterio = Lire et écrire des images satellites et des cartes d'altitude.
folium = Créer une carte interactive, à ouvrir dans un navigateur.
geopy = Mesurer une distance sur la Terre et trouver les coordonnées d'une adresse.
pillow = Ouvrir, redimensionner, retoucher et enregistrer des images.
matplotlib = Tracer des courbes, des barres et des histogrammes.
seaborn = Tracer des graphiques statistiques en peu de lignes.
plotly = Créer des graphiques interactifs, à ouvrir dans un navigateur.
bokeh = Créer des graphiques interactifs et des tableaux de bord.
altair = Décrire un graphique par ses données plutôt que par ses traits.
opencv-python = Analyser des images et des vidéos : contours, formes, mouvements.
scikit-image = Traiter des images scientifiques : filtrer, mesurer, découper.
imageio = Lire et écrire des images et des animations.
av = Lire et écrire des fichiers de vidéo et de son, avec FFmpeg.
moviepy = Couper, assembler et titrer des vidéos.
qrcode = Créer des codes QR.
python-barcode = Créer des codes-barres.
mutagen = Lire et modifier le titre, l'artiste et la pochette d'un fichier de musique.
music21 = Étudier et écrire des partitions.
trimesh = Mesurer et modifier des objets 3D faits de triangles.
meshio = Convertir des maillages d'un format à un autre.
ezdxf = Lire et écrire des dessins techniques DXF.
cadquery = Dessiner des pièces 3D avec un programme.
openpyxl = Lire et écrire des classeurs Excel.
xlsxwriter = Créer des classeurs Excel, avec leurs graphiques.
python-docx = Créer et modifier des documents Word.
docxtpl = Remplir un modèle Word avec vos données.
python-pptx = Créer et modifier des présentations PowerPoint.
reportlab = Créer des fichiers PDF, comme une facture.
fpdf2 = Créer des fichiers PDF simples, avec peu de code.
pypdf = Lire, découper et réunir des fichiers PDF.
pdfplumber = Extraire le texte et les tableaux d'un PDF.
pymupdf = Lire, modifier et convertir en images des fichiers PDF.
pyyaml = Lire et écrire des fichiers YAML, souvent des réglages.
sqlalchemy = Interroger plusieurs sortes de bases avec le même code.
alembic = Faire évoluer les tables d'une base, étape par étape.
peewee = Ranger des objets dans une petite base, avec peu de code.
tinydb = Garder des données dans un simple fichier JSON.
psycopg2-binary = Se connecter à une base PostgreSQL.
pymysql = Se connecter à une base MySQL ou MariaDB.
oracledb = Se connecter à une base Oracle.
pymongo = Se connecter à une base MongoDB.
redis = Se connecter à une base Redis.
elasticsearch = Chercher dans de nombreux textes, avec un serveur Elasticsearch.
neo4j = Se connecter à une base Neo4j, faite de points et de liens.
influxdb-client = Envoyer et lire des mesures datées, dans une base InfluxDB.
pyserial = Parler à une carte ou à un appareil branché sur un port série.
pymodbus = Lire et commander un automate, par le protocole Modbus.
paho-mqtt = Échanger des messages entre des objets connectés, par MQTT.
bleak = Parler à des appareils Bluetooth basse énergie.
python-can = Échanger des messages sur un bus CAN, comme celui d'une voiture.
cantools = Traduire les messages d'un bus CAN en valeurs lisibles, à partir d'un fichier DBC.
asyncua = Parler à des machines industrielles, par le protocole OPC UA.
pynmea2 = Lire les phrases envoyées par un récepteur GPS.
python-snap7 = Lire et commander un automate Siemens S7.
pyvisa = Commander des appareils de mesure, comme un oscilloscope.
scikit-rf = Étudier des circuits de radiofréquence.
ikpy = Calculer les angles d'un bras de robot pour atteindre un point.
cryptography = Chiffrer et déchiffrer des données.
paramiko = Se connecter à un autre ordinateur par SSH.
scapy = Fabriquer et lire des paquets réseau, sur un réseau où vous en avez le droit.
netmiko = Configurer des routeurs et des commutateurs par SSH.
dnspython = Interroger les serveurs de noms d'internet.
netaddr = Calculer sur des adresses et des réseaux IP.
pyotp = Créer et vérifier des codes à usage unique, comme ceux d'un téléphone.
argon2-cffi = Protéger des mots de passe avec Argon2 avant de les garder.
bcrypt = Protéger des mots de passe avec bcrypt avant de les garder.
pynacl = Chiffrer et signer des messages, avec libsodium.
ldap3 = Interroger un annuaire d'entreprise LDAP.
boto3 = Employer les services d'Amazon Web Services.
google-cloud-storage = Ranger des fichiers dans Google Cloud.
azure-storage-blob = Ranger des fichiers dans Microsoft Azure.
docker = Lancer et surveiller des conteneurs Docker.
kubernetes = Commander une grappe de serveurs Kubernetes.
psutil = Connaître la mémoire, le processeur et les programmes de l'ordinateur.
watchdog = Réagir quand un fichier est créé ou modifié.
celery = Confier des tâches longues à d'autres programmes.
pika = Échanger des messages par un serveur RabbitMQ.
kafka-python = Échanger des flux de messages par un serveur Kafka.
prometheus-client = Publier des mesures de votre programme pour Prometheus.
apscheduler = Lancer une fonction à une heure ou à un intervalle donnés.
stripe = Gérer des paiements avec Stripe.
python-stdnum = Vérifier un IBAN, un numéro de TVA ou un autre numéro officiel.
holidays = Connaître les jours fériés d'un pays.
numpy-financial = Calculer un emprunt, un placement ou une rentabilité.
babel = Écrire les nombres, les dates et les monnaies selon la langue.
phonenumbers = Vérifier et mettre en forme des numéros de téléphone.
pycountry = Connaître les pays, les langues et les monnaies, avec leurs codes.
yfinance = Lire des cours de bourse publiés par Yahoo.
ccxt = Lire les cours de nombreuses plateformes de cryptomonnaies.
python-telegram-bot = Créer un robot pour Telegram.
discord-py = Créer un robot pour Discord.
twilio = Envoyer des SMS et gérer des appels avec Twilio.
slack-sdk = Envoyer des messages dans Slack et y répondre.
icalendar = Lire et écrire des agendas au format iCalendar.
gtts = Faire lire un texte à voix haute, par le service de Google Traduction.
pygame-ce = Créer des jeux en deux dimensions, avec images, sons et clavier.
pymunk = Simuler des chocs et la gravité en deux dimensions.
textual = Créer une application dans le terminal, avec des boutons et des listes.
pyside6 = Créer des applications de bureau avec des fenêtres, grâce à Qt.
pydantic = Vérifier et convertir des données reçues.
python-dotenv = Lire des réglages dans un fichier .env.
python-dateutil = Lire des dates écrites de plusieurs façons et calculer avec elles.
rich = Afficher des couleurs et des tableaux dans le terminal.
typer = Créer une commande de terminal, avec ses options et son aide.
click = Créer une commande de terminal à partir de fonctions.
tqdm = Montrer l'avancement d'une boucle.
loguru = Noter ce que fait un programme, dans un fichier ou à l'écran.
tabulate = Afficher des données en tableau de texte.
gitpython = Lire et modifier un dépôt Git. Git doit être installé.
orjson = Lire et écrire du JSON, dates et tableaux NumPy compris.
xmltodict = Lire un document XML comme un dictionnaire.
rapidfuzz = Comparer des textes qui se ressemblent, malgré les fautes de frappe.
pendulum = Calculer avec des dates et des fuseaux horaires.
humanize = Écrire des tailles, des nombres et des durées de façon lisible.
joblib = Garder le résultat d'un calcul et répartir le travail sur plusieurs cœurs.
hypothesis = Tester une fonction Python avec de nombreuses valeurs inventées.
pytest = Tester du code Python. Pour tester du Feron, employez \`feron tester\`.
`
    .trim()
    .split("\n")
    .map((l) => l.split(" = ", 2)),
);
