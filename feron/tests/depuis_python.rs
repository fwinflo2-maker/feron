//! `feron depuis-python` : la traduction ne devine rien, et ce qu'elle rend
//! fait la même chose que l'original.

use feron::depuis_python::{traduire, Traduction};
use std::path::PathBuf;
use std::process::Command;

fn traduction(source: &str) -> Traduction {
    traduire(source).unwrap_or_else(|r| panic!("ligne {} : {}", r.ligne, r.message))
}

/// Traduit un programme que Feron sait écrire en entier.
fn complete(source: &str) -> String {
    let t = traduction(source);
    let restes: Vec<&String> = t
        .remarques
        .iter()
        .filter(|r| r.bloquante)
        .map(|r| &r.message)
        .collect();
    assert!(t.est_complete(), "{restes:?}\n{}", t.texte);
    t.texte
}

/// Traduit et exécute sans Python ; rend ce qui s'affiche.
fn afficher(nom: &str, source: &str) -> String {
    let dossier = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("depuis_python");
    std::fs::create_dir_all(&dossier).unwrap();
    let chemin = dossier.join(format!("{nom}.fe"));
    let texte = complete(source);
    std::fs::write(&chemin, &texte).unwrap();
    let fini = Command::new(env!("CARGO_BIN_EXE_feron"))
        .arg(&chemin)
        .env("FERON_PYTHON", "python-absent")
        .output()
        .unwrap();
    let erreurs = String::from_utf8_lossy(&fini.stderr);
    assert!(fini.status.success(), "{erreurs}\n{texte}");
    String::from_utf8(fini.stdout)
        .unwrap()
        .replace("\r\n", "\n")
}

#[test]
fn la_mise_en_page_et_les_commentaires_restent() {
    let python = "\
# Une remise.
def remise(prix, taux=0.1):  # en euros
    \"\"\"Prix après remise.\"\"\"

    if prix > 100 and not taux is None:
        return prix * (1 - taux)
    elif prix == 0:
        return None
    return prix


print(remise(200), sep=\", \")
";
    let feron = "\
# Une remise.
fonction remise(prix, taux=0.1):  # en euros
    \"\"\"Prix après remise.\"\"\"

    si prix > 100 et non taux est rien:
        renvoyer prix * (1 - taux)
    sinon si prix == 0:
        renvoyer rien
    renvoyer prix


afficher(remise(200), séparateur=\", \")
";
    assert_eq!(complete(python), feron);
}

#[test]
fn les_mots_de_feron_restent_des_noms_possibles() {
    let python = "\
si = 2
texte = str(si)
longueur = len(texte)
liste = list(texte)
def rien(pour, fin=0):
    return pour + fin
print(si, longueur, liste, rien(1, fin=2), rien(pour=3))
";
    assert_eq!(afficher("noms", python), "2 1 [\"2\"] 3 3\n");
}

#[test]
fn les_instructions_de_python_gardent_leur_sens() {
    let python = "\
import math
a = b = []
a.append(1)
grille = [0, 0, 0]
grille[0] = grille[1] = len(b) + 1
c, (d, *e) = 1, (2, 3, 4)
print(a, b, grille, c, d, e)
for i, x in enumerate('ab', start=1): print(i, x, end=';')
print()
def compter(n=3):
    total = 0
    def plus():
        nonlocal total
        total += n
        return total
    return plus
plus = compter()
plus()
print(plus(), math.sqrt(16), [y for y in range(5) if y % 2], {k: v for k, v in zip('ab', (1, 2))})
def jour(n):
    match n:
        case 6 | 7:
            return 'repos'
        case _:
            return 'travail'
print(jour(6), jour(1), 1 < c + 2 < 9, 'x' if a else 'y', -7 // 2, 2 ** 10)
try:
    raise ValueError('non')
except (KeyError, ValueError) as erreur:
    print('vu', erreur)
finally:
    print('fin')
";
    let attendu = "\
[1] [1] [2, 2, 0] 1 2 [3, 4]
1 a;2 b;
6 4.0 [1, 3] {\"a\": 1, \"b\": 2}
repos travail vrai x -4 1024
vu non
fin
";
    assert_eq!(afficher("instructions", python), attendu);
}

#[test]
fn le_else_d_une_boucle_ou_d_un_try() {
    let python = "\
def premier(n):
    for d in range(2, n):
        if n % d == 0:
            break
    else:
        return True
    return False
print([n for n in range(2, 12) if premier(n)])
for a in [1, 2]:
    for b in [1, 2]:
        if a == b == 2:
            break
    else:
        print('fini', a)
        continue
    print('coupé', a)
    break
else:
    print('jamais')
while False:
    pass
else:
    print('rien à faire')
for x in ['1', 'a']:
    try:
        n = int(x)
    except ValueError:
        print('non')
    else:
        print('oui', n)
def essai(x):
    try:
        n = int(x)
        # un commentaire
        if n < 0: raise KeyError(n)
    except ValueError:
        print('texte')
    else:
        try:
            print('inverse', 1 / n)
        except ArithmeticError:
            return 'zéro'
        else:
            print('bien')
        finally:
            print('dedans')
    finally:
        print('fin')
    return 'sortie'
print(essai('2'), essai('a'), essai('0'))
";
    let attendu = "\
[2, 3, 5, 7, 11]
fini 1
coupé 2
rien à faire
oui 1
non
inverse 0.5
bien
dedans
fin
texte
fin
dedans
fin
sortie sortie zéro
";
    assert_eq!(afficher("sinon", python), attendu);
}

#[test]
fn ce_que_la_bibliotheque_de_python_a_appris() {
    let python = "\
import sys
compte = 0
def f(x):
    if x:
        global compte
        compte += x
    assert (x is not None), ('message', x)
    assert (x == 0 or
            x > 0), 'négatif'
    return compte
[a, b] = [1, 2]
[c] = [3]
print(a, b, c, f(2), sum(n * k for n, k in [(1, 2), (3, 4)]), max(len(k) for k, v in {'ab': 1}.items()))
try:
    f(1), f(1)
except KeyboardInterrupt:
    print('interrompu')
print(f(0))
print('erreur', 3, file=sys.stderr)
";
    assert_eq!(afficher("appris", python), "1 2 3 2 14 2\n4\n");
}

#[test]
fn les_textes_et_leurs_formats() {
    let python = "\
nom, n = 'Zoé', 3.14159
print(f'{nom:>5}|{n:.2f}|{\"oui\" if n else \"non\"}|{{}}')
print('%s a %d points, %.1f%%, %-4s|' % (nom, 12, n, 'a'), '{} et {nom!s:>4}'.format(1, nom=nom))
print('a\\tb', r'\\d', 'l\\'été ' 'collé', \"\"\"deux
lignes\"\"\")
print('a,b,c'.split(','), '-'.join(['x', 'y']), ' x '.strip(), 'abc'.replace('b', ''), 'abc'[::-1])
";
    let attendu = "  Zoé|3.14|oui|{}
Zoé a 12 points, 3.1%, a   | 1 et  Zoé
a\tb \\d l'été collé deux
lignes
[\"a\", \"b\", \"c\"] x-y x ac cba
";
    assert_eq!(afficher("textes", python), attendu);
}

#[test]
fn les_fonctions_ajoutees_donnent_le_resultat_de_python() {
    let python = "\
print('ab'.ljust(4) + '|' + 'ab'.rjust(4) + '|' + 'ab'.center(5, '*') + '|' + '-5'.zfill(4))
print('abcabc'.find('c'), 'abc'.find('z'), 'abcabc'.rfind('b'), 'abc'.rfind('z'), 'élan vital'.title())
print('a b c'.rsplit(' ', 1), 'a,b,c'.split(',', 1), 'a=b=c'.partition('='), 'a=b=c'.rpartition('='), 'x'.rpartition('='))
print('a\\nb\\n'.splitlines(), 'xxaxx'.strip('x'), 'xxa'.lstrip('x'), 'axx'.rstrip('x'), 'un.fe'.removesuffix('.fe'))
print('12'.isdigit(), ''.isdigit(), 'ab1'.isalpha(), 'aBc'.swapcase(), any([0, 1]), all([0, 1]), all([]))
print('a.py'.endswith(('.fe', '.py')), 'a.py'.startswith(('b', 'c')))
print(hex(255), bin(5), hex(-16), divmod(17, 5), max([], default=7), min([3, 1], default=7), max(['a', 'bbb'], default='', key=len))
d = {}
d.setdefault('a', []).append(1)
print(d, [1, 2, 3].index(3), d.pop('z', None))
";
    let attendu = "\
ab  |  ab|**ab*|-005
2 -1 4 -1 Élan Vital
[\"a b\", \"c\"] [\"a\", \"b,c\"] (\"a\", \"=\", \"b=c\") (\"a=b\", \"=\", \"c\") (\"\", \"\", \"x\")
[\"a\", \"b\"] a a a un
vrai faux faux AbC vrai faux vrai
vrai faux
0xff 0b101 -0x10 (3, 2) 7 1 bbb
{\"a\": [1]} 2 rien
";
    assert_eq!(afficher("aides", python), attendu);
}

#[test]
fn les_classes() {
    let python = "\
from dataclasses import dataclass, field
from enum import Enum

class Etat(Enum):
    OUVERT = 1
    FERME = 2

@dataclass
class Point:
    x: int
    y: int = 0

@dataclass
class Panier:
    articles: list = field(default_factory=list)
    def ajoute(self, a):
        self.articles.append(a)
        self.dernier = a

@dataclass
class Fixe:
    nom: str
    notes: list = field(default_factory=list)
    def moyenne(self):
        return sum(self.notes) / len(self.notes)

class Animal:
    def __init__(self, nom):
        self._nom = nom
    @property
    def nom(self):
        return self._nom
    def __str__(self):
        return f'{type(self).__name__} {self.nom}'
    def __lt__(self, autre):
        return self.nom < autre.nom
    def __iter__(self):
        return iter(self.nom)

class Chat(Animal):
    def __init__(self):
        super().__init__('chat')

p = Panier()
p.ajoute(3)
print(Point(1) == Point(1, 0), Point(1).y, p.articles, Panier().articles, p.dernier)
print(Fixe('a', [1, 2]).moyenne(), Fixe('a').notes)
print(Chat(), sorted([Chat(), Animal('ane')])[0], Etat.OUVERT.name, Etat.FERME.value, [l for l in Chat()][0])
";
    let attendu = "\
vrai 0 [3] [] 3
1.5 []
Chat chat Animal ane OUVERT 2 c
";
    assert_eq!(afficher("classes", python), attendu);
}

#[test]
fn ce_que_feron_n_a_pas_est_nomme_et_arrete_le_programme() {
    for (ligne, python) in [
        (2, "def f():\n    yield 1\n"),
        (1, "if (n := 3) > 2:\n    print(n)\n"),
        (1, "@autre\nclass M(Enum):\n    A = 1\n"),
        (2, "@autre\nclass C(A, B):\n    pass\n"),
        (1, "@autre.deleter\ndef f():\n    pass\n"),
        (
            3,
            "try:\n    f = 1\nexcept (KeyError, StopIteration):\n    f = 2\n",
        ),
        (1, "class A(B, C):\n    pass\n"),
        (2, "a = 1\nprint(eval('a'))\n"),
        (1, "x = b'abc'\n"),
        (1, "x = 3j\n"),
        (1, "type Nom = str\n"),
    ] {
        let t = traduction(python);
        assert!(!t.est_complete(), "{python}{}", t.texte);
        let reste = t.remarques.iter().find(|r| r.bloquante).unwrap();
        assert_eq!(reste.ligne, ligne, "{python}{}", reste.message);
        assert!(t.texte.contains("À REPRENDRE"), "{}", t.texte);
        assert!(t.texte.contains("échouer("), "{}", t.texte);
        // Le reste du programme se lit quand même.
        feron::analyser(&t.texte).unwrap_or_else(|e| panic!("{}\n{}", e.message, t.texte));
    }
}

#[test]
fn ce_qui_change_de_sens_est_signale() {
    let t = traduction("print(round(2.5))\n");
    assert!(t.est_complete());
    assert!(t.remarques.iter().any(|r| r.message.contains("arrondir()")));
}

#[test]
fn un_programme_illisible_est_refuse() {
    let erreur = traduire("x = 1\nprint('abc\n").err().unwrap();
    assert_eq!(erreur.ligne, 2);
}

#[test]
fn la_commande_n_ecrase_rien() {
    let dossier = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("depuis_python_commande");
    let _ = std::fs::remove_dir_all(&dossier);
    std::fs::create_dir_all(&dossier).unwrap();
    std::fs::write(dossier.join("a.py"), "print(1)\n").unwrap();
    std::fs::write(dossier.join("reste.py"), "x = b'a'\n").unwrap();
    let lancer = |arguments: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_feron"))
            .arg("depuis-python")
            .args(arguments)
            .current_dir(&dossier)
            .output()
            .unwrap()
    };
    let montre = lancer(&["a.py", "--montrer"]);
    assert_eq!(
        String::from_utf8_lossy(&montre.stdout).trim(),
        "afficher(1)"
    );
    assert!(!dossier.join("a.fe").exists());
    assert!(lancer(&["a.py"]).status.success());
    std::fs::write(dossier.join("a.fe"), "à moi").unwrap();
    assert!(!lancer(&["a.py"]).status.success());
    assert_eq!(
        std::fs::read_to_string(dossier.join("a.fe")).unwrap(),
        "à moi"
    );
    assert!(lancer(&["a.py", "--remplacer"]).status.success());
    assert_eq!(
        std::fs::read_to_string(dossier.join("a.fe")).unwrap(),
        "afficher(1)\n"
    );
    assert_eq!(lancer(&["reste.py"]).status.code(), Some(1));
    assert!(dossier.join("reste.fe").exists());
    assert!(!lancer(&["absent.py"]).status.success());
}
