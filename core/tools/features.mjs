// LA TABLE fonction × fournisseur du cœur — tirée des déclarations Rust
// (`pub const FEATURES` de chaque domaine inscrit au registre,
// `capabilities/features.rs`), sans compiler. Appelée par `gen-capabilities.mjs`,
// qui l'écrit dans `core/FEATURES.md` et la contrôle (`--check`, dans `check.sh`).
//
// La règle est celle de `capabilities::provider_of` : le PREMIER fournisseur
// disponible rend la fonction. `Jellyfin` avec un serveur : en direct si la
// route l'a trouvé joignable d'ici, sinon par le relais (`session/route`).
import { existsSync, readFileSync } from "node:fs";
import { resolve } from "node:path";

const SOURCE = "core/crates/tentacle-core/src";

/** Le texte d'un fichier Rust, sans son module de tests en ligne (`#[cfg(test)] mod tests { … }`). */
function withoutTests(text) {
  const at = text.search(/#\[cfg\(test\)\]\s*mod\s+[a-z_]+\s*\{/);
  return at < 0 ? text : text.slice(0, at);
}

/** Les domaines inscrits au registre, dans son ordre. */
function registeredDomains(root) {
  const registry = readFileSync(resolve(root, SOURCE, "capabilities/features.rs"), "utf8");
  return [...registry.matchAll(/crate::([a-z_]+)::FEATURES/g)].map((match) => match[1]);
}

/** Les fonctions qu'un domaine déclare : `Feature::new("clé", &[fournisseurs])`. */
function featuresOf(root, domain) {
  const candidates = [`${domain}/features.rs`, `${domain}/mod.rs`].map((path) => resolve(root, SOURCE, path));
  const file = candidates.find((path) => existsSync(path) && /\bFeature::new\(/.test(readFileSync(path, "utf8")));
  if (!file) return [];
  const text = withoutTests(readFileSync(file, "utf8"));
  return [...text.matchAll(/Feature::new\(\s*"([^"]+)"\s*,\s*&\[([^\]]*)\]\s*,?\s*\)/g)].map(([, key, list]) => ({
    key,
    supplies: [...list.matchAll(/Supply::(TentacleWith\("([^"]+)"\)|JellyfinDirect|Jellyfin|Local|Tentacle)/g)].map((supply) =>
      supply[2] ? { kind: "TentacleWith", capability: supply[2] } : { kind: supply[1] },
    ),
  }));
}

const label = (supply) =>
  ({
    Jellyfin: "Jellyfin",
    JellyfinDirect: "Jellyfin en direct seulement",
    Local: "cœur (appareil)",
    Tentacle: "serveur",
    TentacleWith: `serveur si \`${supply.capability}\``,
  })[supply.kind];

/** Qui rend la fonction : sans serveur, avec un serveur qui déclare tout, avec un serveur qui ne déclare rien. */
function providerIn(supplies, situation) {
  for (const supply of supplies) {
    if (supply.kind === "Local") return "cœur (appareil)";
    if (supply.kind === "Jellyfin") return situation === "direct" ? "Jellyfin" : "Jellyfin (direct si joignable, sinon relais)";
    // Avec un serveur, c'est lui qui tient la fonction : son relais ne la rend pas.
    if (supply.kind === "JellyfinDirect" && situation === "direct") return "Jellyfin";
    if (supply.kind === "Tentacle" && situation !== "direct") return "serveur";
    if (supply.kind === "TentacleWith" && situation === "declared") return "serveur";
  }
  return "— (absente)";
}

export function featuresTable(root) {
  const rows = [];
  for (const domain of registeredDomains(root)) {
    for (const feature of featuresOf(root, domain)) {
      const cells = [
        `\`${feature.key}\``,
        feature.supplies.map(label).join(" → "),
        providerIn(feature.supplies, "direct"),
        providerIn(feature.supplies, "declared"),
        providerIn(feature.supplies, "older"),
      ];
      rows.push(`| ${cells.join(" | ")} |`);
    }
  }
  const text = `<!-- GÉNÉRÉ par \`node core/tools/gen-capabilities.mjs\` — ne pas retoucher à la main. -->
# Les fonctions du cœur, et qui les rend

Lu dans les \`FEATURES\` des domaines inscrits au registre (\`capabilities/features.rs\`). Le premier fournisseur
disponible rend la fonction (\`capabilities::provider_of\`). « Jellyfin » avec un serveur Tentacle : **en direct**
depuis l'appareil si le serveur publie une adresse de Jellyfin joignable d'ici et que le compte n'est pas restreint au-delà
de Jellyfin, **sinon par le relais** du serveur ; le web, une TV jumelée et une session de profil passent toujours par
le relais (\`session/route\`). Une fonction absente n'a ni bouton, ni requête, ni erreur.

| Fonction | Fournisseurs, dans l'ordre | Sans serveur (direct) | Avec un serveur qui la déclare | Avec un serveur qui ne la déclare pas |
|---|---|---|---|---|
${rows.join("\n")}
`;
  return { text, count: rows.length };
}
