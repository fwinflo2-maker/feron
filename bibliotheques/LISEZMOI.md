# Bibliothèques officielles

Expérimentales, en version 0.1. Leur rôle, leurs limites et leurs conventions sont dans
[Bibliothèques](../docs/BIBLIOTHEQUES.md). Un exemple complet :
[l'application de tâches](../applications/taches/LISEZMOI.md).

## validation

```
importer validation comme v

INSCRIPTION = v.un_objet({
    "nom": v.un_texte(minimum=1, maximum=80),
    "âge": v.un_entier(minimum=0, maximum=150),
    "courriel": v.facultatif(v.un_texte(format="courriel")),
})

examen = INSCRIPTION.examiner({"nom": "", "âge": 30})
pour faute dans examen.fautes:
    afficher(faute)
```

```text
nom : ne peut pas être vide
```

`valider` renvoie la valeur, ou signale une `ErreurValidation` dont `fautes` donne le
détail. `.règle(condition, message)` ajoute une vérification, entre champs par exemple.
`un_texte(motif=r"[A-Z]{2}-\d{3}", nom_attendu="un code comme AB-123")` suit une
[expression régulière](../feron/docs/GRAMMAIRE.md#motifs).

## journal

```
importer journal

j = journal.Journal("boutique", sorties=[fonction(ligne): afficher(ligne[21:])])
j.info("vente", montant=120, client="Awa Koné", mot_de_passe="abc")
j.avec_contexte(commande=12).attention("stock bas", reste=2)
```

```text
info      boutique : vente montant=120 client="Awa Koné" mot_de_passe=***
attention boutique : stock bas commande=12 reste=2
```

Sans `sorties`, les lignes vont sur la sortie d'erreur. `journal.fichier("app.log")`
écrit dans un fichier et le fait tourner. `forme="json"` donne un objet par ligne.

## commandes

```
importer commandes
importer validation


fonction saluer(nom, fois):
    retourner "\n".joindre([f"Bonjour, {nom} !"] * fois)


app = commandes.Application("salut", "Dit bonjour")
app.action(saluer, [
    commandes.valeur("nom", "qui saluer"),
    commandes.option("fois", "combien de fois", validation.un_entier(1, 9, convertir=vrai), défaut=1, court="f"),
])
app.lancer(["Awa", "-f", "2"])
afficher(app.lancer(["--aide"]))
```

```text
Bonjour, Awa !
Bonjour, Awa !
Dit bonjour

Utilisation : salut NOM [OPTIONS]

  NOM  qui saluer

  -f, --fois FOIS  combien de fois (par défaut : 1)
0
```

Dans un vrai programme : `quitter(app.lancer(programme.arguments()))`. Code de sortie :
0 réussi, 1 échec, 2 commande mal écrite.

## base

```
importer base

avec base.ouvrir_base(":memory:") comme b:
    b.migrer([["create table notes (id integer primary key, titre text not null)"]])
    avec b.transaction():
        b.insérer("insert into notes (titre) values (?)", ["Appeler Awa"])
    afficher(b.lire("select * from notes where titre like ?", ["%Awa%"]))
```

```text
[{"id": 1, "titre": "Appeler Awa"}]
```

**Une valeur ne se colle jamais dans la requête** : elle va dans la liste, à la place d'un
`?`. Sinon, un texte bien choisi peut lire ou effacer toute la base.

Dans un bloc `tout ou rien`, la base suit le bloc : elle valide ou annule avec les variables.

```
importer base

b = base.ouvrir_base(":memory:")
b.exécuter("create table comptes (nom text, solde integer)")
b.exécuter("insert into comptes values ('Awa', 100)")
retraits = []
essayer:
    tout ou rien:
        retraits.ajouter(500)
        b.exécuter("update comptes set solde = solde - ?", [500])
        exige b.lire_une("select solde from comptes")["solde"] >= 0, "solde insuffisant"
sauf ErreurContrat comme e:
    afficher(e, retraits, b.lire("select * from comptes"))
```

```text
solde insuffisant [] [{"nom": "Awa", "solde": 100}]
```

| Adresse | Pilote à installer |
| --- | --- |
| `boutique.db`, `:memory:` | aucun |
| `postgresql://qui:secret@machine/base` | `feron installer "psycopg[binary]"` |
| `mariadb://…`, `mysql://…` | `feron installer pymysql cryptography` |

- `isolation="validée"`, `"répétable"` ou `"sérialisable"` règle ce qu'un autre programme peut changer entre deux lectures.
- `ErreurConflit` : un autre programme écrit au même endroit. `transactions.rejouer(f)` recommence le bloc.
- `ErreurIncertaine` : la connexion s'est coupée pendant la validation. La base a peut-être tout gardé : relisez-la.
- Avec PostgreSQL, `insérer` rend le numéro si la requête finit par `returning id`.
- MariaDB et MySQL valident d'elles-mêmes quand on crée une table : `migrer` les refuse, et un bloc le signale.
- Ne laissez pas un mot de passe dans le programme : lisez l'adresse avec `programme.variable`.

## envois

Un paiement, un SMS, un e-mail : ce qui part ne s'annule pas. La boîte d'envoi range la demande avec les données, dans la même
transaction, puis l'envoie.

```
importer base
importer envois

b = base.ouvrir_base(":memory:")
boîte = envois.Boîte(b)

tout ou rien:
    boîte.prévoir("sms", {"numéro": "+229 01 00 00 00", "texte": "Commande prête"}, clé="commande-12")

fonction service(envoi):
    # Donnez envoi.clé au service : il ne le fera pas deux fois.
    afficher("Envoi", envoi.clé, ":", envoi.contenu["texte"])
    retourner "reçu"

afficher(boîte.envoyer(service), "fait,", longueur(boîte.incertains()), "incertain")
```

```text
Envoi commande-12 : Commande prête
1 fait, 0 incertain
```

| Ce que fait le service | État de l'envoi |
| --- | --- |
| il répond | fait |
| il dit non, ou n'est pas joint : signalez `envois.PasEnvoyé` | à faire, avec la même clé |
| toute autre erreur | **incertain** : `boîte.trancher(clé, fait=…)` après l'avoir demandé au service |
| le programme s'arrête en route | incertain, après `boîte.reprendre()` au démarrage |

## client_http

```
importer client_http

r = client_http.obtenir("https://api.exemple.org/villes", {"pays": "TG"}, délai=5)
afficher(r.vérifier().json())
```

`vérifier` signale une erreur si le code n'est pas entre 200 et 299. `Client` garde la
connexion ouverte pour plusieurs demandes au même serveur.

## web

```
importer validation
importer web

app = web.Application("notes")
NOTE = validation.un_objet({"titre": validation.un_texte(1, 80)})

@app.route("POST", "/notes")
fonction ajouter(requête):
    note = requête.valider(NOTE)
    retourner web.Réponse(note, code=201)

afficher(app.essayer_demande("POST", "/notes", json={"titre": "Lait"}).corps)
```

```text
{"titre": "Lait"}
```

`app.servir()` ouvre le service sur `http://127.0.0.1:8000`. Ce serveur sert à travailler.
En production, donnez `app` à un serveur WSGI, derrière un serveur frontal en HTTPS.

## canaux

Des messages dans les deux sens, sans que le client ait à redemander. Le serveur :

```
importer canaux

fonction répondre(canal, demande):
    message = canal.recevoir()
    tant que message != rien:
        canal.envoyer(f"reçu : {message}")
        message = canal.recevoir()

canaux.Serveur(répondre, port=8001).servir()
```

Et le client, ou une page web avec `new WebSocket("ws://127.0.0.1:8001")` :

```
importer canaux

avec canaux.ouvrir_canal("ws://127.0.0.1:8001") comme c:
    c.envoyer("bonjour")
    afficher(c.recevoir(délai=5))
```

`recevoir` donne `rien` quand l'autre côté a fermé. Une page d'un autre site est refusée,
sauf si `origines` la nomme. Le serveur est à part de `web`, sur son propre port.

## fenetres

```
importer fenetres

f = fenetres.Fenêtre("Bonjour")
nom = f.champ("Votre nom")
réponse = f.étiquette()
f.bouton("Saluer", fonction(): réponse.changer(f"Bonjour, {nom.valeur} !"), principal=vrai)
f.ouvrir_fenêtre()
```

`champ`, `choix`, `case`, `liste_de` et `étiquette` se placent de haut en bas. Une
`ErreurValeur` ou une `ErreurFichier` dans une action s'affiche dans une boîte ; toute
autre erreur ferme la fenêtre et garde sa trace.

## Tests

    feron tester tests
