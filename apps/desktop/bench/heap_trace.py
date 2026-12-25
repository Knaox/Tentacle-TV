#!/usr/bin/env python3
"""Nomme et regroupe un relevé du tas (`tentacle-gpui/src/heap_trace.rs`, binaire `bench`, NON dépouillé de ses noms).

    python3 apps/desktop/bench/heap_trace.py <dossier> <rang> [--top N] [--deep N] [--against <rang>] [--grep mot]

`<dossier>/heap-<rang>.txt` et `maps-<rang>.txt` : ce que l'app a écrit (`touch <dossier>/ask` : un rang de plus).
Regroupe par les `--deep` premiers appels de NOTRE code et de GPUI, allocateur et bibliothèque standard ôtés.
`--against` : ce qui a grossi depuis un autre rang. `--grep` : les piles qui portent ce mot, en entier.
`--pages` : ce que le tas garde pour rien — par taille de bloc, ce qui vit dans les pages de mimalloc et ce qu'elles
occupent (`pages-<rang>.txt`, écrit par `heap_pages.rs`).
"""
import argparse
import bisect
import collections
import pathlib
import re
import subprocess

# Ce qui alloue pour le compte d'un autre.
NOISE = re.compile(
    r"^(<)?(alloc|core|std|hashbrown|smallvec|__rust|__rdl|__rg|bytes|indexmap|tentacle_gpui::(big_alloc|heap_trace))"
    r"|::heap_trace::|BigAlloc|GlobalAlloc|__libc_start|_start$|^clone|start_thread|^<?\(?dyn |FnOnce|RawVec|raw_vec"
)


class Names:
    """Les noms des adresses, d'après les tables des fichiers chargés."""

    def __init__(self, maps):
        self.files, self.tables = [], {}
        first = {}
        for line in maps.read_text().splitlines():
            parts = line.split(None, 5)
            if len(parts) < 6 or not parts[5].startswith("/"):
                continue
            start, end = (int(part, 16) for part in parts[0].split("-"))
            path = parts[5].removesuffix(" (deleted)")
            first.setdefault(path, start - int(parts[2], 16))
            self.files.append((start, end, path, first[path]))

    def table(self, path):
        if path not in self.tables:
            out = subprocess.run(["nm", "-C", "--defined-only", path], capture_output=True, text=True).stdout
            found = []
            for line in out.splitlines():
                at, kind, name = line.split(" ", 2)
                if kind in "tTwW":
                    found.append((int(at, 16), re.sub(r"::h[0-9a-f]{16}$", "", name)))
            self.tables[path] = sorted(found)
        return self.tables[path]

    def of(self, address):
        for start, end, path, base in self.files:
            if start <= address < end:
                table = self.table(path)
                rank = bisect.bisect_right(table, (address - base, "\uffff")) - 1
                if rank >= 0:
                    return table[rank][1]
                return pathlib.Path(path).name
        return hex(address)


def groups(folder, rank, deep, word):
    names, cache = Names(folder / f"maps-{rank}.txt"), {}
    sums = collections.defaultdict(lambda: [0, 0, 0])
    for line in (folder / f"heap-{rank}.txt").read_text().splitlines():
        size, blocks, largest, *frames = line.split()
        for frame in frames:
            if frame not in cache:
                cache[frame] = names.of(int(frame, 16))
        stack = [cache[frame] for frame in frames]
        if word:
            if not any(word in name for name in stack):
                continue
            kept = tuple(stack[:deep])
        else:
            kept = tuple([name for name in stack if not NOISE.search(name)][:deep])
        entry = sums[kept]
        entry[0] += int(size)
        entry[1] += int(blocks)
        entry[2] = max(entry[2], int(largest))
    return sums


def pages(folder, rank):
    """Par taille de bloc : combien de pages, le vivant, le résident ; les plus gros gâchis d'abord."""
    rows = [tuple(map(int, line.split())) for line in (folder / f"pages-{rank}.txt").read_text().splitlines()]
    used, resident = sum(row[2] for row in rows) / 2**20, sum(row[3] for row in rows) / 2**20
    print(f"mimalloc : {resident:.1f} Mio résidents pour {used:.1f} vivants")
    print(f"{'bloc':>9} {'pages':>6} {'vivant':>8} {'résident':>9} {'perdu':>7}  (Mio)")
    for block, count, live, held in sorted(rows, key=lambda row: row[2] - row[3])[:20]:
        print(f"{block:>9} {count:>6} {live / 2**20:>8.2f} {held / 2**20:>9.2f} {(held - live) / 2**20:>7.2f}")


def main():
    ask = argparse.ArgumentParser()
    ask.add_argument("folder", type=pathlib.Path)
    ask.add_argument("rank", type=int)
    ask.add_argument("--top", type=int, default=25)
    ask.add_argument("--deep", type=int, default=5)
    ask.add_argument("--against", type=int)
    ask.add_argument("--grep")
    ask.add_argument("--pages", action="store_true")
    args = ask.parse_args()
    if args.pages:
        pages(args.folder, args.rank)
        return
    now = groups(args.folder, args.rank, args.deep, args.grep)
    before = groups(args.folder, args.against, args.deep, args.grep) if args.against else {}
    print(f"vivant : {sum(entry[0] for entry in now.values()) / 2**20:.1f} Mio", end="")
    print(f" (rang {args.against} : {sum(entry[0] for entry in before.values()) / 2**20:.1f})" if before else "")
    rows = [(size - before.get(stack, [0])[0], size, blocks, largest, stack) for stack, (size, blocks, largest) in now.items()]
    for grown, size, blocks, largest, stack in sorted(rows, reverse=True)[: args.top]:
        print(f"{grown / 2**20:8.2f} Mio  (tenu {size / 2**20:.2f}, {blocks} blocs, le plus grand {largest / 1024:.0f} Kio)")
        for name in stack:
            print(f"            {name[:170]}")


if __name__ == "__main__":
    main()
