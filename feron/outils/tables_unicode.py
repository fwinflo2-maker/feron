"""Écrit src/unicode/tables.rs : décompositions canoniques et ordre des accents.

    python outils/tables_unicode.py

À relancer seulement pour passer à une version plus récente d'Unicode. Ces tables
ne changent jamais pour un caractère qui existe déjà.
"""

import unicodedata
from pathlib import Path


def main():
    decompositions, classes = [], []
    for code in range(0x110000):
        c = chr(code)
        # Les syllabes du coréen se calculent, dans src/unicode.rs.
        ecrite = "" if 0xAC00 <= code <= 0xD7A3 else unicodedata.decomposition(c)
        if ecrite and not ecrite.startswith("<"):
            parties = [int(p, 16) for p in ecrite.split()] + [0]
            composable = unicodedata.normalize("NFC", c) == c
            decompositions.append((code, parties[0], parties[1], composable))
        classe = unicodedata.combining(c)
        if classe:
            if classes and classes[-1][1] == code - 1 and classes[-1][2] == classe:
                classes[-1][1] = code
            else:
                classes.append([code, code, classe])
    compositions = sorted((a, b, code) for code, a, b, composable in decompositions if composable)
    lignes = [
        f"//! Unicode {unicodedata.unidata_version}. Écrit par outils/tables_unicode.py : ne pas modifier.",
        "",
        "/// Caractère, puis les deux qui le composent ; 0 s'il n'y en a qu'un.",
        f"pub static DECOMPOSITIONS: [(u32, u32, u32); {len(decompositions)}] = [",
        *(f"    ({c:#x}, {a:#x}, {b:#x})," for c, a, b, _ in decompositions),
        "];",
        "",
        "/// Deux caractères, puis celui qu'ils composent.",
        f"pub static COMPOSITIONS: [(u32, u32, u32); {len(compositions)}] = [",
        *(f"    ({a:#x}, {b:#x}, {c:#x})," for a, b, c in compositions),
        "];",
        "",
        "/// Premier et dernier caractères d'une suite d'accents, et leur classe.",
        f"pub static CLASSES: [(u32, u32, u8); {len(classes)}] = [",
        *(f"    ({a:#x}, {b:#x}, {k})," for a, b, k in classes),
        "];",
        "",
    ]
    sortie = Path(__file__).resolve().parents[1] / "src" / "unicode" / "tables.rs"
    sortie.parent.mkdir(exist_ok=True)
    sortie.write_text("\n".join(lignes), encoding="utf-8", newline="\n")
    print(f"{len(decompositions)} décompositions, {len(classes)} suites d'accents")


if __name__ == "__main__":
    main()
