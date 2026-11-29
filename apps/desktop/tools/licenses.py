#!/usr/bin/env python3
"""La liste des composants tiers du BUREAU GPUI, pour Crédits › Licences.

    python apps/desktop/tools/licenses.py          # réécrit le fichier de données
    python apps/desktop/tools/licenses.py --check  # sort en erreur s'il n'est plus à jour

Lit `cargo metadata` (livré avec cargo : aucun outil à installer ; `--locked` : le verrou ne bouge pas,
seules les sources des crates d'une AUTRE cible manquantes se téléchargent — vérifiées par le verrou,
aucun script n'est lancé) pour chacune des trois cibles livrées, suit depuis le binaire `tentacle-gpui` les seules dépendances
NORMALES (ni de développement, ni de compilation : elles ne sont pas embarquées) et écrit, par
composant : nom, version, licence SPDX, cibles où il est embarqué, adresse de sa source.

Les crates de Tentacle (le bureau, le moteur, la façade) ne sont pas des composants tiers ; une copie
RETOUCHÉE de `apps/desktop/vendor/` en est un, avec sa mention. À relancer après toute montée du verrou.
"""

import json
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
OUT = os.path.join(ROOT, "crates", "tentacle-gpui-accounts", "src", "help", "licenses.tsv")
BINARY = "tentacle-gpui"
# (lettre du fichier, triple de la cible) : Windows, macOS (Apple Silicon), Linux.
TARGETS = [("w", "x86_64-pc-windows-msvc"), ("m", "aarch64-apple-darwin"), ("l", "x86_64-unknown-linux-gnu")]
VENDOR = os.path.join(ROOT, "vendor")


def metadata(triple):
    """`cargo metadata` résolu pour une cible."""
    raw = subprocess.run(
        ["cargo", "metadata", "--format-version", "1", "--locked", "--filter-platform", triple],
        cwd=ROOT,
        check=True,
        capture_output=True,
    ).stdout
    return json.loads(raw)


def embedded(meta):
    """Les identifiants des paquets atteints depuis le binaire par des dépendances normales."""
    nodes = {node["id"]: node for node in meta["resolve"]["nodes"]}
    start = next(p["id"] for p in meta["packages"] if p["name"] == BINARY)
    seen, stack = set(), [start]
    while stack:
        current = stack.pop()
        if current in seen:
            continue
        seen.add(current)
        for dep in nodes[current]["deps"]:
            if any(kind["kind"] is None for kind in dep["dep_kinds"]):
                stack.append(dep["pkg"])
    return seen


def vendored(package):
    path = os.path.normcase(os.path.abspath(package["manifest_path"]))
    return path.startswith(os.path.normcase(VENDOR) + os.sep)


def row(package):
    """(nom, version, licence, source, mention) ; `None` : une crate de Tentacle."""
    is_vendor = vendored(package)
    if package["source"] is None and not is_vendor:
        return None
    license = package.get("license") or (
        "LicenseRef-" + os.path.basename(package["license_file"]) if package.get("license_file") else "NOASSERTION"
    )
    source = package.get("repository") or ""
    if not source and (package["source"] or "").startswith("git+"):
        source = package["source"][4:].split("#")[0].split("?")[0]
    if not source:
        source = f"https://crates.io/crates/{package['name']}/{package['version']}"
    note = ""
    if is_vendor:
        folder = os.path.basename(os.path.dirname(package["manifest_path"]))
        note = f"Modified copy: apps/desktop/vendor/{folder} (see its README)"
    return package["name"], package["version"], " ".join(license.replace("/", " OR ").split()), source, note


def collect():
    rows = {}
    for letter, triple in TARGETS:
        meta = metadata(triple)
        packages = {p["id"]: p for p in meta["packages"]}
        for ident in embedded(meta):
            described = row(packages[ident])
            if described is None:
                continue
            key = described[:2]
            entry = rows.setdefault(key, {"row": described, "targets": set()})
            entry["targets"].add(letter)
    lines = [
        "# Composants tiers du bureau GPUI — ÉCRIT par apps/desktop/tools/licenses.py, jamais à la main.",
        "# nom\tversion\tlicence\tcibles (w Windows, m macOS, l Linux)\tsource\tmention",
    ]
    for key in sorted(rows, key=lambda k: (k[0].lower(), k[1])):
        name, version, license, source, note = rows[key]["row"]
        targets = "".join(letter for letter, _ in TARGETS if letter in rows[key]["targets"])
        lines.append("\t".join([name, version, license, targets, source, note]))
    return "\n".join(lines) + "\n"


def main():
    text = collect()
    if "--check" in sys.argv:
        current = open(OUT, encoding="utf-8").read() if os.path.exists(OUT) else ""
        if current != text:
            print("licenses.tsv n'est plus à jour : python apps/desktop/tools/licenses.py", file=sys.stderr)
            sys.exit(1)
        return
    with open(OUT, "w", encoding="utf-8", newline="\n") as file:
        file.write(text)
    print(f"{text.count(chr(10)) - 2} composants → {os.path.relpath(OUT, ROOT)}")


if __name__ == "__main__":
    main()
