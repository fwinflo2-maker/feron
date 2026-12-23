"""Essaie `feron suivre` sur une vraie fenêtre : le programme change pendant
qu'il tourne et garde son état.

    python essai_suivre.py chemin/vers/feron.exe
"""
import os
import subprocess
import sys
import tempfile
import time

MODELES = '''classe Compteur:
    attribut privé n = 0

    fonction ajouter(soi):
        soi.n += 1

    fonction dire(soi):
        retourner f"A{soi.n}"


fonction titre():
    retourner "avant"
'''
PROGRAMME = '''depuis écran importer Colonne, Texte, lancer
depuis modeles importer Compteur, titre

c = Compteur()
c.ajouter()
c.ajouter()
constante SIGNE = "+"


fonction vue():
    retourner Colonne(Texte(titre()), Texte(c.dire()), Texte(SIGNE))


fonction battre():
    afficher("vu", titre(), c.dire(), SIGNE)


lancer(vue, titre="Essai de feron suivre", rythme=200, au_rythme=battre)
'''


def ecrire(chemin, texte):
    with open(chemin, "w", encoding="utf-8", newline="") as f:
        f.write(texte)


def principal(feron):
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as dossier:
        modeles = os.path.join(dossier, "modeles.fe")
        programme = os.path.join(dossier, "p.fe")
        sortie = os.path.join(dossier, "sortie.txt")
        ecrire(modeles, MODELES)
        ecrire(programme, PROGRAMME)
        with open(sortie, "wb") as f:
            p = subprocess.Popen([feron, "suivre", programme], stdout=f, stderr=f)
        deja = 0

        def attendre(texte):
            nonlocal deja
            fin = time.monotonic() + 15
            while time.monotonic() < fin:
                with open(sortie, encoding="utf-8", errors="replace") as f:
                    lu = f.read()
                if texte in lu[deja:]:
                    print("ok     ", texte)
                    deja = len(lu)
                    return
                time.sleep(0.1)
            raise SystemExit(f"ÉCHEC   « {texte} » n'est pas venu ; reçu :\n{lu[deja:]}")

        try:
            attendre("vu avant A2 +")
            ecrire(modeles, MODELES.replace("A{soi.n}", "B{soi.n}").replace("avant", "après"))
            attendre("vu après B2 +")
            ecrire(programme, PROGRAMME.replace('"+"', '"*"'))
            attendre("vu après B2 *")
            ecrire(modeles, MODELES.replace('"avant"', "("))
            attendre("l'ancienne version continue")
            attendre("vu après B2 *")
            ecrire(modeles, MODELES)
            attendre("vu avant A2 *")
        finally:
            subprocess.run(["taskkill", "/PID", str(p.pid), "/T", "/F"], capture_output=True)
            p.wait()


principal(os.path.abspath(sys.argv[1]))
