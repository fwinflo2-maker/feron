# Un texte de plusieurs mégaoctets, construit, remplacé, découpé et compté.
morceaux = []
for n in range(60000):
    morceaux.append("Le marché de Lomé ouvre à " + str(n % 24) + " heures")
page = "\n".join(morceaux)
page = page.replace("marché", "port").upper()
lignes = page.split("\n")
mots = 0
for ligne in lignes:
    mots = mots + len(ligne.split())
journal = ""
for n in range(100000):
    journal = journal + "ligne;"
print(len(page), page.count("LOMÉ"), mots, len(journal))
