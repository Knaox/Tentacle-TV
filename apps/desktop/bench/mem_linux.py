#!/usr/bin/env python3
"""La mémoire d'un processus sous LINUX, dans les mesures qu'on lit ailleurs, ventilée par poste.

    python3 apps/desktop/bench/mem_linux.py <pid> [--top N] [--json]

Les totaux (`/proc/<pid>/smaps_rollup`, `status`) :
  - PSS    : la colonne « Mémoire » du Moniteur système de Plasma (KSysGuard prend la mémoire
             PROPORTIONNELLE quand `smaps_rollup` se lit, sinon la privée, sinon la résidente) ;
  - RSS    : tout ce qui est en mémoire physique, bibliothèques partagées comprises (`top`, `ps`) ;
  - privé  : ce que le processus est seul à tenir (USS : `Private_Clean` + `Private_Dirty`) ;
  - anonyme: le tas et les piles (`RssAnon`) — ce que le CODE alloue ;
  - VRAM   : la mémoire de la carte NVIDIA tenue par le processus (`nvidia-smi pmon`), hors RSS.
Puis chaque POSTE (tas, pilote NVIDIA, Mesa et LLVM, chaîne de lecture, polices, binaire…) en RSS, PSS
et privé, et les plus gros mappages. `--json` : les mêmes nombres (Mio) sur une ligne, pour un relevé.
"""
import collections
import json
import os
import re
import subprocess
import sys

MB = 1024.0

# (poste, motif sur le chemin du mappage) — le premier qui correspond l'emporte.
POSTS = [
    ("tas (brk)", r"^\[heap\]$"),
    ("pile principale", r"^\[stack\]$"),
    ("anonyme (mmap : allocateurs, piles des fils)", r"^\[anon"),
    ("mémoire partagée (memfd, shm)", r"^/memfd:|^/dev/shm/|^/SYSV"),
    ("périphérique GPU (/dev/nvidia*, /dev/dri)", r"^/dev/(nvidia|dri)"),
    ("pilote NVIDIA", r"libnvidia|libGLX_nvidia|libEGL_nvidia|libGLESv\d_nvidia|nvidia.*\.so"),
    ("Mesa et LLVM", r"libLLVM|libvulkan_|libgallium|_mesa|libglapi|libdrm|/dri/|libSPIRV|libclang"),
    ("chaîne de lecture (mpv, FFmpeg)", r"libmpv|libav\w+\.so|libplacebo|libsw(scale|resample)|libdav1d|libass"),
    ("polices", r"\.(ttf|otf|ttc|pcf\.gz|pfb)$|fontconfig"),
    ("autres bibliothèques", r"\.so(\.|$)"),
    ("autres fichiers", r"^/"),
    ("noyau (vdso, vvar)", r"^\["),
]


def post_of(name, exe=None):
    if exe and name == exe:
        return "binaire de l'app"
    for post, pattern in POSTS:
        if re.search(pattern, name):
            return post
    return "autres fichiers"


def rollup(pid):
    values = {}
    for line in open(f"/proc/{pid}/smaps_rollup"):
        found = re.match(r"(\w+):\s+(\d+) kB", line)
        if found:
            values[found.group(1)] = int(found.group(2))
    return values


def status(pid):
    values = {}
    for line in open(f"/proc/{pid}/status"):
        found = re.match(r"(\w+):\s+(\d+)", line)
        if found:
            values[found.group(1)] = int(found.group(2))
    return values


def vram_mb(pid):
    """La mémoire de carte tenue par le processus (Mio) ; None sans carte NVIDIA ou sans réponse."""
    try:
        out = subprocess.run(
            ["nvidia-smi", "pmon", "-c", "1", "-s", "m"], capture_output=True, text=True, timeout=10
        ).stdout
    except (OSError, subprocess.TimeoutExpired):
        return None
    total, seen = 0, False
    for line in out.splitlines():
        parts = line.split()
        if len(parts) >= 4 and parts[1] == str(pid) and parts[3].isdigit():
            total += int(parts[3])
            seen = True
    return total if seen else None


def mappings(pid):
    """Par mappage : nom → [rss, pss, privé] (Kio)."""
    by_name = collections.defaultdict(lambda: [0, 0, 0])
    name = None
    for line in open(f"/proc/{pid}/smaps"):
        if re.match(r"^[0-9a-f]+-[0-9a-f]+ ", line):
            parts = line.split(None, 5)
            name = parts[5].strip() if len(parts) > 5 else "[anon]"
            name = re.sub(r" \(deleted\)$", "", name)
            continue
        found = re.match(r"(Rss|Pss|Private_Clean|Private_Dirty):\s+(\d+) kB", line)
        if found and name is not None:
            index = {"Rss": 0, "Pss": 1}.get(found.group(1), 2)
            by_name[name][index] += int(found.group(2))
    return by_name


def measure(pid):
    roll, stat = rollup(pid), status(pid)
    posts = collections.defaultdict(lambda: [0, 0, 0])
    maps = mappings(pid)
    exe = os.readlink(f"/proc/{pid}/exe").removesuffix(" (deleted)")
    for name, values in maps.items():
        post = posts[post_of(name, exe)]
        for index in range(3):
            post[index] += values[index]
    private = roll.get("Private_Clean", 0) + roll.get("Private_Dirty", 0)
    totals = {
        "pss": roll.get("Pss", 0) / MB,
        "rss": roll.get("Rss", 0) / MB,
        "private": private / MB,
        "anon": stat.get("RssAnon", 0) / MB,
        "file": stat.get("RssFile", 0) / MB,
        "shmem": stat.get("RssShmem", 0) / MB,
        "swap": roll.get("Swap", 0) / MB,
        "threads": stat.get("Threads", 0),
        "vram": vram_mb(pid),
    }
    return totals, posts, maps


def main():
    args = sys.argv[1:]
    top = 12
    if "--top" in args:
        at = args.index("--top")
        top = int(args[at + 1])
        del args[at : at + 2]
    pid = int(next(arg for arg in args if not arg.startswith("--")))
    totals, posts, maps = measure(pid)
    if "--json" in sys.argv:
        flat = {key: (round(value, 1) if isinstance(value, float) else value) for key, value in totals.items()}
        flat["posts"] = {post: [round(v / MB, 1) for v in values] for post, values in posts.items()}
        print(json.dumps(flat, ensure_ascii=False))
        return
    vram = "—" if totals["vram"] is None else f"{totals['vram']} Mio"
    print(
        f"PSS {totals['pss']:.0f} Mio (Moniteur système) · RSS {totals['rss']:.0f} · privé {totals['private']:.0f} · "
        f"anonyme {totals['anon']:.0f} · fichiers {totals['file']:.0f} · shm {totals['shmem']:.0f} · "
        f"swap {totals['swap']:.0f} · fils {totals['threads']} · VRAM {vram}"
    )
    print(f"  {'RSS':>7} {'PSS':>7} {'privé':>7}  poste")
    for post, values in sorted(posts.items(), key=lambda item: -item[1][1]):
        if values[0]:
            print(f"  {values[0] / MB:7.1f} {values[1] / MB:7.1f} {values[2] / MB:7.1f}  {post}")
    print(f"  les {top} plus gros mappages (PSS) :")
    short = lambda name: name if len(name) < 70 else "…" + name[-68:]
    for name, values in sorted(maps.items(), key=lambda item: -item[1][1])[:top]:
        print(f"  {values[0] / MB:7.1f} {values[1] / MB:7.1f} {values[2] / MB:7.1f}  {short(name)}")


if __name__ == "__main__":
    main()
