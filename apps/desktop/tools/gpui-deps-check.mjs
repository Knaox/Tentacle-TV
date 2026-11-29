#!/usr/bin/env node
// La garde « une ZONE n'est qu'une VUE » du bureau GPUI : une crate d'écrans ne dépend que de
// `tentacle-client` (la porte du moteur), `tentacle-gpui-kit`, `gpui`, `gpui-base` et `serde*`.
// Ni requête HTTP, ni règle recopiée, ni autre zone, ni la coquille.
//
//   node apps/desktop/tools/gpui-deps-check.mjs        # sort en erreur si une arête interdite existe
//
// Tolérances (décidées, écrites ici) :
//  - `tentacle-gpui-player` porte le NATIF de la vidéo (libmpv, couches, fenêtres) ;
//  - `tentacle-gpui-browse` et `tentacle-gpui-detail` peuvent dépendre de `tentacle-gpui-player`
//    pour l'APERÇU seulement (`preview::*`) — « Lire » reste une navigation vers `/watch/<id>` ;
//  - le kit, la coquille et le binaire sont au socle (ils portent le pont, les images, le natif) ;
//  - `tentacle-gpui-octave` porte le NATIF de l'écoute (`audio/`, copie du bureau d'avant) : la
//    liaison libmpv du lecteur (`video::mpv`, `hooks::silent` seulement) et le canal de ses évènements ;
//  - `schemars` : la dérivation qu'exige `#[derive(Action)]` de GPUI pour une action NOMMÉE qu'une autre
//    zone construit par son nom (`cx.build_action("watch_together::DetailAction", json)` : la fiche ne
//    dépend pas de la zone qui reçoit). Une dérivation, comme `serde` — ni requête, ni règle (23/11, vague 4E).
import { readFileSync, readdirSync, statSync } from "node:fs";
import { dirname, join, resolve } from "node:path";
import { fileURLToPath } from "node:url";

const crates = resolve(dirname(fileURLToPath(import.meta.url)), "../crates");
const VIEW_ONLY = ["browse", "detail", "accounts", "admin", "social", "extensions", "octave"].map((zone) => `tentacle-gpui-${zone}`);
const ALLOWED = new Set(["tentacle-client", "tentacle-gpui-kit", "gpui", "gpui-base", "serde", "serde_json", "schemars"]);
const EXTRA = {
  "tentacle-gpui-browse": new Set(["tentacle-gpui-player"]),
  "tentacle-gpui-detail": new Set(["tentacle-gpui-player"]),
  "tentacle-gpui-octave": new Set(["tentacle-gpui-player", "futures-channel", "futures-util"]),
};
// Ce qu'un écran n'écrit jamais lui-même (le moteur le fait) : requêtes, sockets, fichiers de données.
const FORBIDDEN_IN_SOURCE = [/\breqwest::/, /\bureq::/, /\bstd::net::/, /\btokio::net::/, /\brusqlite::/];

/** Les noms des dépendances d'une section `[dependencies]` (pas celles de développement). */
function dependencies(manifest) {
  const section = /^\[dependencies\]\s*$([\s\S]*?)(?=^\[|\Z)/m.exec(`${manifest}\n[`)?.[1] ?? "";
  return [...section.matchAll(/^([A-Za-z0-9_-]+)\s*=/gm)].map((match) => match[1]);
}

function* sources(dir) {
  for (const name of readdirSync(dir)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) yield* sources(path);
    else if (name.endsWith(".rs")) yield path;
  }
}

const problems = [];
for (const crate of VIEW_ONLY) {
  const root = join(crates, crate);
  for (const name of dependencies(readFileSync(join(root, "Cargo.toml"), "utf8"))) {
    if (!ALLOWED.has(name) && !EXTRA[crate]?.has(name)) problems.push(`${crate} dépend de « ${name} » (une zone ne dépend que de ${[...ALLOWED].join(", ")})`);
  }
  for (const path of sources(join(root, "src"))) {
    const text = readFileSync(path, "utf8");
    for (const pattern of FORBIDDEN_IN_SOURCE) {
      if (pattern.test(text)) problems.push(`${path.slice(crates.length + 1)} emploie ${pattern.source.replace(/\\b|\\/g, "")} (cela passe par le moteur)`);
    }
    if (crate === "tentacle-gpui-octave") {
      for (const use of text.matchAll(/tentacle_gpui_player::([a-z_]+)(?:::([a-z_]+))?/g)) {
        const allowed = (use[1] === "video" && use[2] === "mpv") || use[1] === "hooks";
        if (!allowed) problems.push(`${path.slice(crates.length + 1)} emploie tentacle_gpui_player::${use[1]} (seuls \`video::mpv\` et \`hooks\` sont permis)`);
      }
      continue;
    }
    if (crate !== "tentacle-gpui-browse" && crate !== "tentacle-gpui-detail") continue;
    // L'arête vers le lecteur ne vaut que pour l'aperçu.
    for (const use of text.matchAll(/tentacle_gpui_player::([a-z_]+)/g)) {
      if (use[1] !== "preview") problems.push(`${path.slice(crates.length + 1)} emploie tentacle_gpui_player::${use[1]} (seul \`preview\` est permis)`);
    }
  }
}
if (problems.length > 0) {
  console.error(problems.join("\n"));
  process.exit(1);
}
console.log(`zones : ${VIEW_ONLY.length} crates, aucune arête interdite`);
