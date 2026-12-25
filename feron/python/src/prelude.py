"""Partie Python du pont : ce qui s'écrit mieux en Python qu'en Rust.

Rust appelle ces fonctions avec des objets Python ordinaires. `opaque` désigne
une valeur de Feron emballée par Rust ; `_feron.appeler` l'exécute.
"""

import ast
import asyncio
import builtins
import contextvars
import functools
import importlib
import inspect
import keyword
import operator
import queue
import re
import sys
import threading
import traceback
import types
import weakref
from asyncio import events

# --- Fonctions -------------------------------------------------------------

NORMALE, RESTE, NOMMEE, OPTIONS = range(4)


@functools.lru_cache(maxsize=4096)
def _fabrique(parametres, asynchrone, fichier, ligne):
    """Compile une fonction Python qui a la même signature que la fonction Feron.

    Des bibliothèques lisent les noms et les valeurs par défaut des paramètres :
    une vraie signature évite d'avoir à les imiter une par une.
    """
    ecrits, positions, nommes = [], [], []
    etoile = False
    for rang, (nom, place, a_defaut) in enumerate(parametres):
        defaut = f"=_d[{rang}]" if a_defaut else ""
        if place == RESTE:
            etoile = True
            ecrits.append(f"*{nom}")
            positions.append(f"*{nom}")
        elif place == OPTIONS:
            ecrits.append(f"**{nom}")
            nommes.append(f"**{nom}")
        elif place == NOMMEE:
            if not etoile:
                etoile = True
                ecrits.append("*")
            ecrits.append(nom + defaut)
            nommes.append(f"{nom!r}: {nom}")
        else:
            ecrits.append(nom + defaut)
            positions.append(nom)
    appel = f"_appeler(_f, ({''.join(p + ', ' for p in positions)}), {{{', '.join(nommes)}}})"
    debut, corps = ("async def", f"await _executer(lambda: {appel})") if asynchrone else ("def", appel)
    source = f"def _fabrique(_f, _d):\n {debut} _({', '.join(ecrits)}): return {corps}\n return _\n"
    arbre = ast.parse(source)
    ast.increment_lineno(arbre, max(ligne - 2, 0))
    espace = {"_appeler": _feron.appeler, "_executer": executer_asynchrone}
    exec(compile(arbre, fichier, "exec"), espace)
    return espace["_fabrique"]


def _libre(opaque, asynchrone):
    """Secours pour les noms de paramètres que Python réserve, comme `from`."""
    if asynchrone:

        async def enveloppe(*positions, **nommes):
            return await executer_asynchrone(lambda: _feron.appeler(opaque, positions, nommes))

    else:

        def enveloppe(*positions, **nommes):
            return _feron.appeler(opaque, positions, nommes)

    return enveloppe


def fonction(opaque, nom, module, doc, parametres, defauts, annotations, asynchrone, fichier, ligne):
    reserves = {"_f", "_d", "_", "_appeler", "_executer"}
    if any(keyword.iskeyword(p[0]) or p[0] in reserves for p in parametres):
        f = _libre(opaque, asynchrone)
    else:
        f = _fabrique(parametres, asynchrone, fichier, ligne)(opaque, defauts)
    f.__name__ = nom
    f.__qualname__ = nom
    f.__module__ = module
    f.__doc__ = doc
    if annotations:
        f.__annotations__ = annotations
    f.__feron__ = opaque
    if "tensorflow" in sys.modules:
        # TensorFlow voudrait relire le code source de la fonction comme du
        # Python ; cette marque lui dit de l'appeler telle quelle.
        f.autograph_info__ = {}
    return f


# --- Classes et modules ----------------------------------------------------


# Classes écrites en Feron, tant qu'elles servent.
CLASSES = weakref.WeakSet()


def classe(nom, module, bases, options, membres, annotations):
    def remplir(espace):
        espace["__module__"] = module
        espace["__qualname__"] = nom
        if annotations:
            espace["__annotations__"] = annotations
        # Un par un : avant Python 3.11, `update` ne prévient pas les
        # énumérations, qui ignorent alors leurs membres.
        for cle, valeur in membres.items():
            espace[cle] = valeur
        for f in membres.values():
            f = getattr(f, "__func__", f)
            if isinstance(f, types.FunctionType) and "__feron__" in f.__dict__:
                f.__qualname__ = f"{nom}.{f.__name__}"

    nouvelle = types.new_class(nom, bases, options, remplir)
    CLASSES.add(nouvelle)
    return nouvelle


def copiable(o):
    """Vrai si tout l'état de `o` tient dans son `__dict__` : c'est un objet
    d'une classe écrite en Feron, sans base écrite en C."""
    cls = type(o)
    return cls.__new__ is object.__new__ and any(c in CLASSES for c in cls.__mro__)


def vide(cls):
    """Un objet sans attribut, que Rust remplit ensuite."""
    return cls.__new__(cls)


class ModuleFeron(types.ModuleType):
    """Un module écrit en Feron, vu de Python."""

    def __getattr__(self, nom):
        try:
            return _feron.lire(self.__dict__["__feron__"], nom)
        except KeyError:
            raise AttributeError(f"module {self.__name__!r} has no attribute {nom!r}") from None

    def __dir__(self):
        return sorted({*self.__dict__, *_feron.noms(self.__dict__["__feron__"])})


def module(opaque, nom):
    m = ModuleFeron(nom)
    m.__dict__["__feron__"] = opaque
    return m


def preparer(principal, arguments, dossier, fichier):
    """Donne au programme Feron la place d'un programme Python ordinaire."""
    sys.argv = arguments
    if sys.path and sys.path[0] == "":
        del sys.path[0]
    if dossier is not None:
        sys.path.insert(0, dossier)
    m = module(principal, "__main__")
    if fichier is not None:
        m.__file__ = fichier
    # Un processus lancé par multiprocessing relit ce nom ; celui-ci lui évite
    # d'exécuter le fichier Feron comme s'il était écrit en Python.
    m.__spec__ = importlib.machinery.ModuleSpec("feron.__main__", None, origin=fichier)
    m.__builtins__ = builtins
    sys.modules["__main__"] = m
    if sys.version_info < (3, 12):
        # Ces versions comptent aussi les appels écrits en C : un appel entre
        # Feron et Python vaut pour quatre, et la limite viendrait trop tôt.
        sys.setrecursionlimit(max(sys.getrecursionlimit(), 4000))


# --- Opérations ------------------------------------------------------------

BINAIRES = (
    operator.add, operator.sub, operator.mul, operator.truediv, operator.floordiv, operator.mod,
    operator.pow, operator.matmul, operator.and_, operator.or_, operator.xor, operator.lshift, operator.rshift,
)  # fmt: skip
EN_PLACE = (
    operator.iadd, operator.isub, operator.imul, operator.itruediv, operator.ifloordiv, operator.imod,
    operator.ipow, operator.imatmul, operator.iand, operator.ior, operator.ixor, operator.ilshift, operator.irshift,
)  # fmt: skip
COMPARAISONS = (
    operator.eq, operator.ne, operator.lt, operator.le, operator.gt, operator.ge,
    lambda a, b: a in b,
)  # fmt: skip
UNAIRES = (operator.pos, operator.neg, operator.not_, operator.invert)


def _options(nommes, noms):
    """Accepte `clé=` et `inverse=` là où Python écrit `key=` et `reverse=`."""
    return {noms.get(nom, nom): valeur for nom, valeur in nommes.items()}


_TRI = {"clé": "key", "inverse": "reverse"}


def _ouvrir(chemin, mode="r", *reste, **options):
    options = _options(options, {"encodage": "encoding"})
    if "b" not in mode and len(reste) < 2:
        options.setdefault("encoding", "utf-8")
    return open(chemin, mode, *reste, **options)


INTERNES = {
    "longueur": len,
    "entier": int,
    "décimal": float,
    "texte": str,
    "booléen": bool,
    "liste": list,
    "tuple": tuple,
    "dictionnaire": dict,
    "intervalle": range,
    "minimum": lambda *a, **k: min(*a, **_options(k, _TRI)),
    "maximum": lambda *a, **k: max(*a, **_options(k, _TRI)),
    "somme": sum,
    "arrondir": round,
    "absolu": abs,
    "est_un": isinstance,
    "ouvrir": _ouvrir,
    "propriété": property,
    "statique": staticmethod,
    "de_classe": classmethod,
}


def _retirer(objet, *rang):
    return objet.pop(*rang)


def _position(objet, element):
    try:
        return objet.index(element)
    except ValueError:
        return None


def _inserer(objet, rang, element):
    objet.insert(rang, element)


def _trier(objet, **options):
    return objet.sort(**_options(options, _TRI))


# Méthodes de Feron employées sur un objet Python : `liste.ajouter(x)` marche
# aussi sur une liste donnée par une bibliothèque.
METHODES = {
    "ajouter": lambda o, x: o.append(x) if hasattr(o, "append") else o.add(x),
    "insérer": _inserer,
    "retirer": _retirer,
    "position": _position,
    "compter": lambda o, x: o.count(x),
    "copier": lambda o: o.copy(),
    "inverser": lambda o: o.reverse(),
    "trier": _trier,
    "clés": lambda o: list(o.keys()),
    "valeurs": lambda o: list(o.values()),
    "éléments": lambda o: list(o.items()),
    "obtenir": lambda o, *a: o.get(*a),
    "majuscules": lambda o: o.upper(),
    "minuscules": lambda o: o.lower(),
    "séparer": lambda o, *a: o.split(*a),
    "joindre": lambda o, x: o.join(x),
    "remplacer": lambda o, a, b: o.replace(a, b),
    "nettoyer": lambda o: o.strip(),
    "commence_par": lambda o, x: o.startswith(x),
    "finit_par": lambda o, x: o.endswith(x),
}


def attribut(objet, nom):
    """Lit un attribut ; à défaut, la méthode de Feron qui porte ce nom."""
    try:
        return getattr(objet, nom)
    except AttributeError:
        if nom in METHODES:
            return functools.partial(METHODES[nom], objet)
        if nom == "message" and isinstance(objet, BaseException):
            return str(objet)
        raise


def importer(nom):
    return importlib.import_module(nom)


def depuis(nom_module, nom):
    m = importlib.import_module(nom_module)
    try:
        return getattr(m, nom)
    except AttributeError:
        try:
            return importlib.import_module(f"{nom_module}.{nom}")
        except ModuleNotFoundError as e:
            if e.name != f"{nom_module}.{nom}":
                raise
        raise ImportError(f"cannot import name {nom!r} from {nom_module!r}", name=nom_module) from None


# --- Parcours et ressources ------------------------------------------------


def _parcours_asynchrone(objet):
    suite = type(objet).__aiter__(objet)
    while True:
        try:
            valeur = attendre(suite.__anext__())
        except StopAsyncIteration:
            return
        yield valeur


def iterer(objet):
    if hasattr(type(objet), "__aiter__") and not hasattr(type(objet), "__iter__"):
        return _parcours_asynchrone(objet)
    return iter(objet)


def entrer(objet):
    genre = type(objet)
    if hasattr(genre, "__enter__"):
        return genre.__enter__(objet)
    if hasattr(genre, "__aenter__"):
        return attendre(genre.__aenter__(objet))
    raise TypeError(f"{genre.__name__!r} object does not support the context manager protocol")


def sortir(objet, erreur):
    genre = type(objet)
    trace = erreur.__traceback__ if erreur is not None else None
    details = (type(erreur), erreur, trace) if erreur is not None else (None, None, None)
    if hasattr(genre, "__exit__"):
        return bool(genre.__exit__(objet, *details))
    return bool(attendre(genre.__aexit__(objet, *details)))


# --- Asynchrone ------------------------------------------------------------
#
# Le corps d'une fonction asynchrone de Feron s'exécute dans un fil à part. Le
# fil de la boucle d'événements et lui ne travaillent jamais en même temps : à
# chaque `attendre`, l'un passe la main à l'autre et s'arrête.

_ici = threading.local()


class _Canal:
    def __init__(self):
        self.vers_boucle = queue.SimpleQueue()
        self.vers_corps = queue.SimpleQueue()

    def demander(self, attendu):
        self.vers_boucle.put(("attendre", attendu))
        reussi, valeur = self.vers_corps.get()
        if reussi:
            return valeur
        raise valeur


_au_repos = []


def _ouvrier(taches):
    while True:
        tache = taches.get()
        tache()
        del tache
        if len(_au_repos) >= 32:
            return
        _au_repos.append(taches)


def _dans_un_fil(tache):
    try:
        taches = _au_repos.pop()
    except IndexError:
        taches = queue.SimpleQueue()
        threading.Thread(target=_ouvrier, args=(taches,), daemon=True, name="feron").start()
    taches.put(tache)


def _avec_etat(travail):
    """Prépare `travail` à s'exécuter dans un autre fil comme dans celui-ci."""
    contexte = contextvars.copy_context()
    boucle = events._get_running_loop()
    canal = getattr(_ici, "canal", None)

    def preparee():
        events._set_running_loop(boucle)
        _ici.canal = canal
        try:
            return contexte.run(travail)
        finally:
            events._set_running_loop(None)
            _ici.canal = None

    return preparee


async def executer_asynchrone(travail):
    canal = _Canal()

    def corps():
        _ici.canal = canal
        return travail()

    preparee = _avec_etat(corps)

    def tache():
        try:
            fin = ("fini", preparee())
        except BaseException as e:
            fin = ("échec", e)
        canal.vers_boucle.put(fin)

    _dans_un_fil(tache)
    while True:
        genre, valeur = canal.vers_boucle.get()
        if genre == "fini":
            return valeur
        if genre == "échec":
            try:
                raise valeur
            finally:
                del valeur
        try:
            reponse = (True, await valeur)
        except BaseException as e:
            reponse = (False, e)
        del valeur
        canal.vers_corps.put(reponse)
        del reponse


async def _attendre_seul(attendu):
    return await attendu


def attendre(attendu):
    canal = getattr(_ici, "canal", None)
    if canal is not None:
        return canal.demander(attendu)
    if events._get_running_loop() is not None:
        if inspect.iscoroutine(attendu):
            attendu.close()
        raise RuntimeError("« attendre » s'emploie dans une fonction asynchrone")
    return asyncio.run(_attendre_seul(attendu))


INTERNES["attendre"] = attendre

# --- Erreurs ---------------------------------------------------------------

# Messages fréquents de Python, dits en français. Les autres sont montrés tels
# quels ; l'original reste toujours visible à côté.
_MESSAGES = [
    (r"(?:list|tuple|string|range object|pop) index out of range", "ce rang n'existe pas"),
    (r"(?:list|tuple) assignment index out of range", "ce rang n'existe pas"),
    (r"pop from empty list", "la liste est vide"),
    (r"(?:integer )?(?:division|modulo) (?:or modulo )?by zero|float (?:floor )?division by zero|float division|integer modulo by zero|float modulo(?: by zero)?", "division par zéro"),
    (r"No module named '([^']+)'", "le module « {0} » est introuvable"),
    (r"cannot import name '([^']+)' from '([^']+)'.*", "le module {1} ne contient pas « {0} »"),
    (r"module '([^']+)' has no attribute '([^']+)'.*", "le module {0} ne contient pas « {1} »"),
    (r"(?:type object )?'([^']+)' (?:object )?has no attribute '([^']+)'.*", "un objet {0} n'a pas d'attribut « {1} »"),
    (r"\[Errno 2\] No such file or directory: '(.+)'", "le fichier « {0} » est introuvable"),
    (r"\[Errno 13\] Permission denied: '(.+)'", "l'accès au fichier « {0} » est refusé"),
    (r"invalid literal for int\(\) with base 10: (.+)", "{0} n'est pas un nombre entier"),
    (r"could not convert string to float: (.+)", "{0} n'est pas un nombre"),
    (r"'([^']+)' object is not callable", "un objet {0} ne s'appelle pas comme une fonction"),
    (r"'([^']+)' object is not iterable", "un objet {0} ne se parcourt pas"),
    (r"'([^']+)' object is not subscriptable", "un objet {0} n'a pas d'éléments"),
]  # fmt: skip
_MESSAGES = [(re.compile(motif, re.DOTALL), message) for motif, message in _MESSAGES]


def decrire(erreur):
    """Message en français, nom de la classe avec le message d'origine, et aide."""
    genre = type(erreur)
    nom = genre.__qualname__
    if genre.__module__ not in ("builtins", "__main__"):
        nom = f"{genre.__module__}.{nom}"
    try:
        original = str(erreur)
    except Exception:
        original = ""
    if isinstance(erreur, KeyError) and len(erreur.args) == 1:
        return f"la clé {original} n'existe pas", nom, None
    aide = None
    if isinstance(erreur, ModuleNotFoundError) and erreur.name:
        aide = f"installez la bibliothèque qui le contient : feron installer {_feron.a_installer(erreur.name)}"
    for motif, message in _MESSAGES:
        trouve = motif.fullmatch(original)
        if trouve:
            return message.format(*trouve.groups()), f"{nom}: {original}", aide
    if not original:
        return nom, nom, aide
    return original, nom, aide


def annoter(erreur, note):
    """Ajoute l'endroit du programme Feron aux traces affichées par Python."""
    if hasattr(erreur, "add_note"):
        erreur.add_note(note)


def montrer_trace(erreur):
    traceback.print_exception(type(erreur), erreur, erreur.__traceback__)


# --- Écran et clavier ------------------------------------------------------


def ecrire(texte):
    sys.stdout.write(texte)


def vider():
    if sys.stdout is not None:
        sys.stdout.flush()


def demander(question):
    return input(question)


# --- Pile ------------------------------------------------------------------


def relayer(travail):
    """Prépare `travail` pour le fil à grande pile que Rust va lancer."""
    return _avec_etat(travail)
