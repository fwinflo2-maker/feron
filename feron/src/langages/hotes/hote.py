# Hôte des bibliothèques C : tout ce qui parle l'interface de C, donc aussi
# C++, Rust, Go ou Fortran quand ils l'exportent. Python prête `ctypes`.
import base64, ctypes, ctypes.util, os, sys

ENTREE, SORTIE = sys.stdin.buffer, sys.stdout.buffer
TYPES = {
    "entier": ctypes.c_int, "entier_long": ctypes.c_longlong, "positif": ctypes.c_uint,
    "taille": ctypes.c_size_t, "décimal": ctypes.c_double, "flottant": ctypes.c_float,
    "texte": ctypes.c_char_p, "booléen": ctypes.c_bool, "octet": ctypes.c_ubyte,
    "pointeur": ctypes.c_void_p, "rien": None,
}


class Refus(Exception):
    def __init__(self, genre, message):
        super().__init__(message)
        self.genre = genre


class ErreurDeFeron(Exception):
    pass


class Langage:
    pass


class Bibliotheque:
    def __init__(self, nom, dll):
        self.nom, self.dll = nom, dll


class Fonction:
    def __init__(self, nom, f, types=None, retour=ctypes.c_int):
        self.nom, self.f, self.types = nom, f, types
        f.restype = retour
        if types is not None:
            f.argtypes = types


LANGAGE, objets, numeros, suivant, gardees = Langage(), {}, {}, 1, []
if os.name == "nt":
    VIDER = ctypes.CDLL("ucrtbase").fflush
else:
    VIDER = ctypes.CDLL(None).fflush


def envoyer(t):
    # Ce que printf a écrit sort avant la réponse.
    VIDER(None)
    SORTIE.write(b"\x01F" + t.encode("ascii") + b"\n")
    SORTIE.flush()


def mot(t):
    return "s" + base64.b64encode(str(t).encode("utf-8", "replace")).decode() + ";"


def genre(o):
    return {Langage: "module", Bibliotheque: "bibliothèque", Fonction: "fonction"}.get(type(o), type(o).__name__)


def coder(v):
    global suivant
    if v is None:
        return "n"
    if isinstance(v, bool):
        return "t" if v else "f"
    if isinstance(v, int):
        return f"i{v};"
    if isinstance(v, float):
        return "dNaN;" if v != v else f"d{v!r};".replace("inf", "Infinity")
    if isinstance(v, bytes):
        return mot(v.decode("utf-8", "replace"))
    if isinstance(v, str):
        return mot(v)
    if isinstance(v, (list, tuple)):
        return f"l{len(v)};" + "".join(map(coder, v))
    n = numeros.get(id(v))
    if n is None:
        n = numeros[id(v)] = suivant
        suivant += 1
        objets[n] = [v, 0]
    objets[n][1] += 1
    return f"o{n};" + mot(genre(v))[1:]


def rendre(n):
    if n in objets:
        objets[n][1] -= 1
        if objets[n][1] <= 0:
            numeros.pop(id(objets.pop(n)[0]))


class Rappel:
    """Une fonction de Feron, à donner avec `rappel` pour que C l'appelle."""

    def __init__(self, n):
        self.n = n

    def __call__(self, *v):
        envoyer(f"l3;{mot('appel')}c{self.n};{coder(list(v))}")
        while True:
            m = lire()
            if m[0] == "rendu":
                return m[1]
            if m[0] == "faute":
                raise ErreurDeFeron(m[1], m[2])
            envoyer(repondre(m))


def decoder(t):
    i = 0

    def champ():
        nonlocal i
        f = t.index(";", i)
        c, i = t[i:f], f + 1
        return c

    def valeur():
        nonlocal i
        g = t[i]
        i += 1
        if g in "ntf":
            return {"n": None, "t": True, "f": False}[g]
        c = champ()
        if g == "i":
            return int(c)
        if g == "d":
            return float(c)
        if g == "e":
            raise Refus("type", "un nombre exact n'existe pas en C ; donnez décimal(x) ou texte(x)")
        if g == "s":
            return base64.b64decode(c).decode("utf-8", "replace")
        if g == "l":
            return [valeur() for _ in range(int(c))]
        if g == "m":
            return {valeur(): valeur() for _ in range(int(c))}
        if g == "r":
            return objets[int(c)][0] if c != "0" else LANGAGE
        return Rappel(int(c))

    return valeur()


def lire():
    ligne = ENTREE.readline()
    if not ligne:
        os._exit(0)
    return decoder(ligne.decode("ascii").rstrip("\n"))


def charger(nom):
    racine = os.environ.get("FERON_RACINE", ".")
    locale = os.path.join(racine, nom)
    chemin = locale if os.path.isfile(locale) else None
    if chemin is None and not os.path.dirname(nom):
        if os.name == "nt" and nom in ("c", "m"):
            chemin = "ucrtbase"
        else:
            chemin = ctypes.util.find_library(nom) or nom
    try:
        return Bibliotheque(nom, ctypes.CDLL(chemin or nom))
    except OSError:
        raise Refus("import", f"la bibliothèque C « {nom} » est introuvable ; donnez son nom, ou le chemin de son fichier") from None


def type_de(nom):
    if nom not in TYPES:
        raise Refus("type", f"« {nom} » n'est pas un type de C connu ; il y a : {', '.join(TYPES)}")
    return TYPES[nom]


def declarer(b, nom, types=(), retour="rien"):
    try:
        return Fonction(nom, b.dll[nom], [type_de(t) for t in types], type_de(retour))
    except AttributeError:
        raise Refus("attribut", f"la bibliothèque {b.nom} n'a pas de fonction « {nom} »") from None


def rappel(f, types=(), retour="rien"):
    c = ctypes.CFUNCTYPE(type_de(retour), *map(type_de, types))(f)
    gardees.append(c)
    return c


def attribut(o, nom):
    if o is LANGAGE:
        if nom in ("charger", "rappel"):
            return globals()[nom]
        return charger(nom)
    if isinstance(o, Bibliotheque):
        if nom in ("déclarer", "declarer"):
            return lambda *v, **n: declarer(o, *v, **n)
        try:
            return Fonction(nom, o.dll[nom])
        except AttributeError:
            pass
    raise Refus("attribut", f"un objet {genre(o)} de C n'a pas « {nom} »")


def appeler(f, v, nommes):
    if isinstance(f, Fonction):
        return f.f(*[x.encode("utf-8") if isinstance(x, str) else x for x in v])
    if not callable(f):
        raise Refus("type", f"un objet {genre(f)} de C ne s'appelle pas")
    return f(*v, **nommes)


def traiter(quoi, v):
    if quoi == "bonjour":
        return sys.version.split()[0]
    if quoi == "charger":
        return charger(v[0])
    if quoi == "depuis":
        return attribut(charger(v[0]), v[1]) if v[0] else charger(v[1])
    if quoi == "attribut":
        return attribut(v[0], v[1])
    if quoi == "appeler":
        return appeler(v[0], v[1], v[2])
    if quoi == "methode":
        return appeler(attribut(v[0], v[1]), v[2], v[3])
    if quoi == "comparer" and v[0] in ("==", "!="):
        return (v[1] is v[2]) == (v[0] == "==")
    if quoi == "vrai":
        return True
    if quoi == "texte":
        return f"<{genre(v[0])} {getattr(v[0], 'nom', '')} de C>".replace(" >", ">")
    if quoi == "fermer":
        return None
    raise Refus("type", "cette opération n'existe pas pour un objet de C")


def repondre(m):
    try:
        quoi, rendus, *v = m
        for n in rendus:
            rendre(n)
        return "l2;" + mot("rendu") + coder(traiter(quoi, v))
    except ErreurDeFeron as e:
        return f"l5;{mot('faute')}{mot('')}{mot(e.args[0])}i{e.args[1]};n"
    except Refus as e:
        return f"l5;{mot('faute')}{mot(e.genre)}{mot(e)}nn"
    except Exception as e:
        return f"l5;{mot('faute')}{mot(type(e).__name__)}{mot(e)}nn"


while True:
    envoyer(repondre(lire()))
