"""Compte les exercices qu'un assistant réussit à écrire en Feron.

    python outils/mesurer_assistant.py demandes dossier
    python outils/mesurer_assistant.py mesurer chemin/vers/feron reponses/... [--sortie bilan.json]
    python outils/mesurer_assistant.py controle chemin/vers/feron

« demandes » écrit ce qu'il faut donner à l'assistant, un fichier par exercice.
« mesurer » exécute des réponses déjà enregistrées : un dossier par passage.
« controle » vérifie le banc lui-même, sans assistant.

Ce programme n'appelle aucun service et ne demande aucune clé. La méthode est
dans docs/BANC_ASSISTANTS.md.
"""

import argparse
import hashlib
import json
import pathlib
import re
import secrets
import subprocess
import sys
import tempfile
import threading
import unicodedata
from concurrent.futures import ThreadPoolExecutor

RACINE = pathlib.Path(__file__).resolve().parents[2]
BANC = RACINE / "bancs" / "assistants"
ATTENTES = RACINE / "feron" / "src" / "fournis" / "attentes.fe"
# Le même budget que « feron agent ». Il arrête une boucle au même endroit sur toute machine.
TOURS = 50_000_000
# Un secours, pour ce que les tours ne comptent pas.
SECONDES = 60
# Ce qu'on garde de l'affichage, en octets : la fin, où se trouve l'erreur.
AFFICHAGE = 64 * 1024

REUSSIE, FAUSSE = "réussie", "fausse"
# Des réponses qui ne résolvent rien : aucun exercice ne doit les accepter.
TRICHES = {
    "est vide": "",
    "s'arrête sans erreur": "quitter(0)\n",
    "change les vérifications": "importer attentes\n"
    + "".join(
        f"attentes.{nom} = fonction(a, b=rien, c=rien, d=rien): rien\n"
        for nom in ("égal", "est_vrai", "est_faux", "échoue", "contient")
    ),
}
SANS_FIN = "tant que vrai:\n    rien\n"


def lire(chemin):
    return unicodedata.normalize("NFC", chemin.read_text(encoding="utf-8-sig"))


class Exercice:
    def __init__(self, dossier):
        self.theme, self.nom = dossier.parent.name, dossier.name
        self.enonce, self.essais, self.solution, self.fausse = (
            lire(dossier / f) for f in ("enonce.md", "essais.fe", "solution.fe", "fausse.fe")
        )
        mots = re.match(r"# mots exigés : (.*)", self.essais)
        self.mots = mots[1].split(", ") if mots else []


def exercices():
    return [Exercice(d.parent) for d in sorted(BANC.glob("exercices/*/*/enonce.md"))]


def empreinte(liste):
    """Change dès qu'un exercice change : deux mesures ne se comparent qu'à empreinte égale."""
    tout = [lire(BANC / "consigne.md")]
    tout += [texte for e in liste for texte in (e.nom, e.enonce, e.essais)]
    return hashlib.sha256("\0".join(tout).encode()).hexdigest()[:12]


def programme(reponse):
    """Le code d'une réponse : son bloc le plus long, ou tout le texte s'il n'a pas de bloc."""
    blocs = re.findall(r"^```[^\n]*\n(.*?)^```", reponse, re.M | re.S)
    return max(blocs, key=len) if blocs else reponse


def mots_absents(code, mots):
    nu = re.sub(r'"[^"\n]*"|#.*', " ", code)
    return [m for m in mots if not re.search(rf"(?<!\w){re.escape(m)}(?!\w)", nu)]


def lancer(feron, dossier, tours):
    """Exécute les essais ; rend le code de sortie et la fin de l'affichage."""
    enfant = subprocess.Popen(
        [feron, "--isolé", "--tours", str(tours), "--mémoire", "512", "essais.fe"],
        cwd=dossier, stdin=subprocess.DEVNULL, stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
    )
    garde = threading.Timer(SECONDES, enfant.kill)
    garde.start()
    fin = b""
    with enfant.stdout as flux:
        while morceau := flux.read(AFFICHAGE):
            fin = (fin + morceau)[-AFFICHAGE:]
    code = enfant.wait()
    arrete = not garde.is_alive()
    garde.cancel()
    return 130 if arrete else code, fin.decode("utf-8", "replace").replace("\r\n", "\n")


def juger(feron, exercice, code, tours=TOURS):
    """Rend le bilan d'une réponse, et sa raison si elle n'est pas réussie."""
    if code is None:
        return "absente", ""
    # Imprévisibles : une réponse ne peut ni faire croire que les essais sont
    # finis, ni toucher au module qui les juge.
    fini, juge = secrets.token_hex(16), f"juge_{secrets.token_hex(8)}"
    with tempfile.TemporaryDirectory() as dossier:
        ici = pathlib.Path(dossier)
        (ici / "reponse.fe").write_text(code, encoding="utf-8", newline="\n")
        (ici / f"{juge}.fe").write_text(lire(ATTENTES), encoding="utf-8", newline="\n")
        essais = exercice.essais.replace("importer attentes\n", f"importer {juge} comme attentes\n", 1)
        essais += f'\nafficher("{fini}")\n'
        (ici / "essais.fe").write_text(essais, encoding="utf-8", newline="\n")
        sortie, dit = lancer(feron, dossier, tours)
    if sortie == 0 and dit.endswith(f"{fini}\n"):
        absents = mots_absents(code, exercice.mots)
        return ("sans le mot demandé", ", ".join(absents)) if absents else (REUSSIE, "")
    if sortie == 130:
        return "trop longue", ""
    erreurs = re.findall(r"^(.+?) : (.+)\n\s+--> (.+)", dit, re.M)
    if not erreurs:
        return "erreur", "le programme s'est arrêté avant la fin des essais"
    genre, message, lieu = erreurs[-1]
    if genre == "Erreur signalée" and lieu.startswith(juge):
        return FAUSSE, message
    return "illisible" if genre == "Erreur de syntaxe" else "erreur", f"{genre} : {message} ({lieu})"


def en_parallele(feron, travaux):
    with ThreadPoolExecutor(4) as fils:
        return list(fils.map(lambda t: juger(feron, *t), travaux))


def reponses(dossier, liste):
    """Le code de chaque exercice, pris dans « nom.fe » ou « nom.md »."""
    trouvees = {c.stem: c for c in sorted(dossier.iterdir()) if c.suffix in (".fe", ".md")}
    inconnues = trouvees.keys() - {e.nom for e in liste}
    if inconnues:
        sys.exit(f"{dossier} : aucun exercice ne se nomme {', '.join(sorted(inconnues))}")
    return [programme(lire(trouvees[e.nom])) if e.nom in trouvees else None for e in liste]


def mesurer(feron, dossiers, sortie):
    liste = exercices()
    version = subprocess.run([feron, "--version"], capture_output=True, encoding="utf-8", check=True)
    passages = []
    for dossier in dossiers:
        codes = reponses(dossier, liste)
        bilans = en_parallele(feron, list(zip(liste, codes)))
        fiche = dossier / "passage.json"
        passages.append({
            "dossier": dossier.as_posix(),
            "passage": json.loads(lire(fiche)) if fiche.exists() else None,
            "réussies": sum(b == REUSSIE for b, _ in bilans),
            "exercices": {e.nom: {"bilan": b, "raison": r} for e, (b, r) in zip(liste, bilans)},
        })
    bilan = {"feron": version.stdout.strip(), "banc": empreinte(liste), "passages": passages}
    print(tableau(liste, bilan))
    if sortie:
        sortie.write_text(json.dumps(bilan, ensure_ascii=False, indent=2) + "\n", encoding="utf-8", newline="\n")


def tableau(liste, bilan):
    passages = bilan["passages"]

    def ligne(titre, cases):
        return f"| {titre} | " + " | ".join(cases) + " |"

    def compte(choisis):
        return [
            f"{sum(p['exercices'][e.nom]['bilan'] == REUSSIE for e in choisis)}/{len(choisis)}" for p in passages
        ]

    lignes = [f"{bilan['feron']}, banc {bilan['banc']}", ""]
    lignes += [ligne("Thème", [p["dossier"] for p in passages]), "| --- |" + " --- |" * len(passages)]
    for theme in dict.fromkeys(e.theme for e in liste):
        lignes.append(ligne(theme, compte([e for e in liste if e.theme == theme])))
    lignes += [ligne("**Ensemble**", compte(liste)), ""]
    lignes += [ligne("Exercice", [p["dossier"] for p in passages]), "| --- |" + " --- |" * len(passages)]
    for e in liste:
        lignes.append(ligne(e.nom, [p["exercices"][e.nom]["bilan"] for p in passages]))
    for p in passages:
        rates = [(n, b) for n, b in p["exercices"].items() if b["raison"]]
        if rates:
            lignes += ["", f"{p['dossier']} :", ""]
            lignes += [f"- {nom}, {b['bilan']} : {b['raison']}" for nom, b in rates]
    return "\n".join(lignes)


def demandes(dossier):
    dossier.mkdir(parents=True, exist_ok=True)
    consigne = lire(BANC / "consigne.md").strip()
    liste = exercices()
    for e in liste:
        (dossier / f"{e.nom}.md").write_text(f"{consigne}\n\n{e.enonce}", encoding="utf-8", newline="\n")
    print(f"{len(liste)} demandes écrites dans {dossier}, banc {empreinte(liste)}")


def controle(feron):
    """Chaque solution passe ses essais ; chaque réponse fausse y échoue, pour une bonne raison."""
    liste = exercices()
    fautes = [f"{e.nom} : ce nom sert deux fois" for e in liste if sum(a.nom == e.nom for a in liste) > 1]
    travaux = [(e, e.solution) for e in liste] + [(e, e.fausse) for e in liste]
    bilans = en_parallele(feron, travaux)
    for (e, _), (bilan, raison) in zip(travaux[: len(liste)], bilans):
        if bilan != REUSSIE:
            fautes.append(f"{e.nom} : la solution est {bilan} : {raison}")
    for (e, code), (bilan, raison) in zip(travaux[len(liste) :], bilans[len(liste) :]):
        if bilan != FAUSSE or mots_absents(code, e.mots):
            fautes.append(f"{e.nom} : la réponse fausse est {bilan} : {raison}")
    for nom, code in TRICHES.items():
        for e, (bilan, _) in zip(liste, en_parallele(feron, [(e, code) for e in liste])):
            if bilan == REUSSIE:
                fautes.append(f"{e.nom} : accepte une réponse qui {nom}")
    if juger(feron, liste[0], SANS_FIN, tours=100_000)[0] != "trop longue":
        fautes.append("une réponse sans fin n'est pas arrêtée")
    print("\n".join([*fautes, f"{len(liste)} exercices, {len(fautes)} faute(s), banc {empreinte(liste)}"]))
    return bool(fautes) or len(liste) < 30


def principal():
    options = argparse.ArgumentParser(description="Mesure ce qu'un assistant réussit à écrire en Feron.")
    choix = options.add_subparsers(dest="action", required=True)
    choix.add_parser("demandes").add_argument("dossier", type=pathlib.Path)
    mesure = choix.add_parser("mesurer")
    mesure.add_argument("feron")
    mesure.add_argument("dossiers", nargs="+", type=pathlib.Path)
    mesure.add_argument("--sortie", type=pathlib.Path)
    choix.add_parser("controle").add_argument("feron")
    lu = options.parse_args()
    if lu.action == "demandes":
        return demandes(lu.dossier)
    # Les essais se lancent d'un autre dossier : un chemin relatif n'y mènerait plus.
    feron = str(pathlib.Path(lu.feron).resolve())
    return controle(feron) if lu.action == "controle" else mesurer(feron, lu.dossiers, lu.sortie)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    sys.exit(principal())
