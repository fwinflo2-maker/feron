"""Compare la vitesse et la mémoire de deux exécutables de Feron.

    python outils/comparer_mesures.py ancien nouveau [--essais 9] [programmes...]

Les programmes sont ceux des mesures publiées (site/public/mesures). Les deux
exécutables alternent à chaque essai, pour partager les variations de la machine,
et doivent afficher la même chose : une sortie différente arrête la comparaison.
"""

import argparse
import statistics
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "site" / "public" / "mesures"))
import mesurer  # noqa: E402


def comparer(programme, executables, essais):
    releves = {e: [] for e in executables}
    sorties = set()
    for essai in range(essais + 1):
        for executable in executables if essai % 2 else reversed(executables):
            temps, memoire, sortie = mesurer.executer([executable, f"{programme}.feron"])[:3]
            sorties.add(sortie)
            if essai:  # Le premier essai remplit le cache du disque.
                releves[executable].append((temps, memoire))
    if len(sorties) > 1:
        sys.exit(f"{programme} : les deux exécutables n'affichent pas la même chose")
    return [releves[e] for e in executables]


def main():
    lecteur = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    lecteur.add_argument("ancien")
    lecteur.add_argument("nouveau")
    lecteur.add_argument("programmes", nargs="*", default=list(mesurer.PROGRAMMES))
    lecteur.add_argument("--essais", type=int, default=9)
    choix = lecteur.parse_args()
    executables = [str(Path(e).resolve()) for e in (choix.ancien, choix.nouveau)]
    print("| Programme | Médiane, ms | Écart | Minimum, ms | Mémoire, Mio |")
    print("| --- | --- | --- | --- | --- |")
    for programme in choix.programmes:
        ancien, nouveau = comparer(programme, executables, choix.essais)
        a, b = (statistics.median(t for t, _ in r) for r in (ancien, nouveau))
        ma, mb = (min(t for t, _ in r) for r in (ancien, nouveau))
        ka, kb = (max(m for _, m in r) for r in (ancien, nouveau))
        print(f"| {programme} | {a:.0f} → {b:.0f} | {(b / a - 1) * 100:+.0f} % | {ma:.0f} → {mb:.0f} | {ka:.1f} → {kb:.1f} |", flush=True)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8")
    main()
