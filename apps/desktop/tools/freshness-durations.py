#!/usr/bin/env python3
"""Chaque durée passée par une page du bureau au cache est-elle celle du tableau du moteur ?

Preuve du passage (26/12/2026) : à jouer AVANT de retirer ces durées des pages. Il part avec elles.
    python3 apps/desktop/tools/freshness-durations.py
"""
import glob, re, sys

ROOT = "apps/desktop/crates/"
CALL = re.compile(r"(Resource::cached|Resource::mirrored|engine::prefetch_then|engine::prefetch|engine::shared)(?:::<[^>]*>)?\(")
CONST = re.compile(r"const (\w+): [\w:]*Duration = [\w:]*Duration::from_(secs|millis)\(([\d_]+)\)")
# Une clé rendue par une fonction de la page : son nom au tableau.
KEYS = {
    "page_key()": {"home": "home.page", "reco": "reco.page"}, "rows_key()": "home.rows", "crate::reco::page_key()": "reco.page",
    'cache_key(&model.key).read_as(view_of(kind))': "home.row", "libraries_key()": "libraries", "prepare::libraries_key()": "libraries",
    "first_key(id, &sort::wire(&state))": "library.first", "rights_key(&library)": "deletion.rights", "here_key(&facts)": "settings.here",
    "stats_key(period)": "stats.page", "view_key(id)": "detail.person", "view_key(&person_id)": "detail.person",
    "queries::home_key()": "octave.home", "queries::playlists_key()": "octave.playlists", "queries::moods_key(lang, settled)": "octave.moods",
}


def arguments(source, start):
    depth, args, last, at = 1, [], start, start
    while depth:
        char = source[at]
        if char in "([{":
            depth += 1
        elif char in ")]}":
            depth -= 1
        elif char == "," and depth == 1:
            args.append(source[last:at])
            last = at + 1
        at += 1
    return [" ".join(arg.split()) for arg in args + [source[last:at - 1]]]


def name_of(key, path, source, before):
    read_as = re.search(r'read_as\("([^"]+)"\)', key)
    literal = re.search(r'(?:QueryKey::new|\bkey)\(\s*"([^"]+)"', key)
    if read_as:
        return read_as.group(1)
    if literal:
        name = literal.group(1)
        return "settings.showcase" if name == "showcase" else "settings.document" if "." not in name and name != "libraries" or "settings/docs" in path else name
    if key in KEYS:
        return KEYS[key] if isinstance(KEYS[key], str) else KEYS[key]["reco" if "/reco/" in path else "home"]
    if "/lists/" in path or "/reco/prepare" in path:
        return "list.page" if "/lists/" in path else "reco.card"
    # `key`, `asked`, `key()` : le dernier nom écrit au-dessus, sinon celui de la fonction du fichier.
    near = re.findall(r'(?:QueryKey::new|read_as)\(\s*"([^"]+)"', source[:before]) or re.findall(r'QueryKey::new\(\s*"([^"]+)"', source)
    return near[-1] if near else None


files = {path: open(path, encoding="utf8").read() for path in glob.glob(ROOT + "*/src/**/*.rs", recursive=True) if "kit/src/engine" not in path}
constants = {}
for path, source in files.items():
    for name, unit, value in CONST.findall(source):
        constants.setdefault(name, {})[path] = int(value.replace("_", "")) * (1 if unit == "secs" else 0.001)


def seconds(expression, path):
    parts = expression.split("::")
    homes = constants.get(parts[-1], {})
    if len(parts) == 1:
        crate = path.split("/src/")[0]
        return homes.get(path) or homes.get(path.rsplit("/", 1)[0] + "/mod.rs") or next((v for p, v in homes.items() if p.startswith(crate)), None)
    module = [part for part in parts[:-1] if part not in ("crate", "super")]
    crate, folder = path.split("/src/")[0], path.rsplit("/", 1)[0]
    if module:
        return next((v for p, v in homes.items() if p.startswith(crate) and re.search(rf"/{module[-1]}(/mod)?\.rs$", p)), None)
    parent = folder if path.endswith("/mod.rs") is False else folder.rsplit("/", 1)[0]
    return homes.get(parent + "/mod.rs") or homes.get(parent + ".rs")


table = {}
views = open("core/crates/tentacle-core/src/freshness/views.rs", encoding="utf8").read()
for name, value in re.findall(r'(?:view|title)\("([^"]+)", ([\d_]+)', views):
    table[name] = int(value.replace("_", ""))

wrong, seen = [], 0
for path, source in sorted(files.items()):
    for call in CALL.finditer(source):
        args = arguments(source, call.end())
        duration = args[3] if call.group(1).endswith("mirrored") else args[2]
        name, asked = name_of(args[1], path, source, call.start()), seconds(duration, path)
        seen += 1
        line = f"{path[len(ROOT):]}:{source[:call.start()].count(chr(10)) + 1}  {name}  {duration} = {asked}  tableau : {table.get(name)}"
        good = asked is not None and asked == table.get(name)
        if duration == "fresh":  # `rows.rs` : 300 s pour les titres proches, 30 s sinon — les deux lignes du tableau.
            good = (table["detail.similar"], table["detail.related"]) == (300, 30)
        print(("  " if good else "≠ ") + line)
        if not good:
            wrong.append(line)
print(f"{seen} appels, {len(wrong)} écart(s)")
sys.exit(bool(wrong) or seen < 50)
