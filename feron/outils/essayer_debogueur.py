"""Suit pas à pas un programme qui passe par Python, avec la commande assemblée.

    python outils/essayer_debogueur.py

Les essais sans Python sont dans tests/deboguer.rs.
"""

import json
import os
import subprocess
import sys
import tempfile
import threading
from pathlib import Path

RACINE = Path(__file__).resolve().parent.parent
FERON = RACINE / "target" / "feron" / ("feron.exe" if os.name == "nt" else "feron")

PROGRAMME = """\
importer functools
importer json

fonction ajouter(a, b):
    somme_ = a + b
    retourner somme_

base = 100
total = functools.reduce(ajouter, [1, 2, 3], base)
lu = json.loads("[1, 2]")
essayer:
    json.loads("{")
sauf ErreurValeur comme e:
    afficher("rattrapée")
afficher(total, lu)
"""


class Editeur:
    def __init__(self, programme):
        self.commande = subprocess.Popen(
            [FERON, "deboguer"],
            stdin=subprocess.PIPE,
            stdout=subprocess.PIPE,
            env={**os.environ, "FERON_PYTHON": sys.executable},
        )
        self.avis, self.affiche, self.dernier = [], "", 0
        self.demander("initialize", adapterID="feron")
        self.demander("launch", program=str(programme))
        self.attendre("initialized")

    def recevoir(self):
        taille = 0
        while (ligne := self.commande.stdout.readline().strip()) or not taille:
            if not ligne:
                raise RuntimeError(f"adaptateur fermé\n{self.affiche}")
            taille = int(ligne.split(b":")[1])
        message = json.loads(self.commande.stdout.read(taille))
        if message.get("event") == "output":
            self.affiche += message["body"]["output"]
        return message

    def demander(self, nom, **arguments):
        self.dernier += 1
        demande = {"seq": self.dernier, "type": "request", "command": nom, "arguments": arguments}
        octets = json.dumps(demande).encode()
        self.commande.stdin.write(b"Content-Length: %d\r\n\r\n%s" % (len(octets), octets))
        self.commande.stdin.flush()
        while (message := self.recevoir()).get("request_seq") != self.dernier:
            self.avis.append(message)
        return message.get("body") or message

    def attendre(self, evenement):
        while True:
            message = self.avis.pop(0) if self.avis else self.recevoir()
            if message.get("event") == evenement:
                return message.get("body")

    def pile(self):
        return [(c["id"], c["name"], c["line"]) for c in self.demander("stackTrace", threadId=1)["stackFrames"]]

    def calculer(self, expression, cadre):
        reponse = self.demander("evaluate", expression=expression, frameId=cadre, context="watch")
        return reponse.get("result") or reponse.get("message")


def main():
    with tempfile.TemporaryDirectory() as dossier:
        programme = Path(dossier) / "essai.fe"
        programme.write_text(PROGRAMME, encoding="utf-8")
        e = Editeur(programme)
        # Un programme muet ne doit pas bloquer l'essai.
        garde = threading.Timer(60, e.commande.kill)
        garde.start()
        try:
            e.demander("setBreakpoints", source={"path": str(programme)}, breakpoints=[{"line": 6}, {"line": 15}])
            e.demander("setExceptionBreakpoints", filters=["toutes"])
            e.demander("configurationDone")

            # Python appelle une fonction de Feron : le point y arrête le programme.
            e.attendre("stopped")
            pile = e.pile()
            assert [(nom, ligne) for _, nom, ligne in pile] == [("ajouter()", 6), ("programme", 9)], pile
            assert e.calculer("somme_ + a", pile[0][0]) == "201"
            assert e.calculer("base", pile[-1][0]) == "100"
            e.demander("setBreakpoints", source={"path": str(programme)}, breakpoints=[{"line": 15}])
            e.demander("continue", threadId=1)

            # Une erreur venue de Python arrête à sa ligne, même rattrapée ensuite.
            arret = e.attendre("stopped")
            assert arret["reason"] == "exception", arret
            assert e.pile()[0][2] == 12
            e.demander("continue", threadId=1)

            e.attendre("stopped")
            cadre = e.pile()[0][0]
            assert e.calculer("total", cadre) == "106"
            assert e.calculer("lu[1] + total", cadre) == "108"
            e.demander("continue", threadId=1)
            assert e.attendre("exited")["exitCode"] == 0
            assert e.affiche.split() == ["rattrapée", "106", "[1,", "2]"], e.affiche
        finally:
            garde.cancel()
            e.commande.kill()
            e.commande.wait()
    print("débogueur avec Python : réussi")


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
