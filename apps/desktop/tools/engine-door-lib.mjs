// Les relevés PURS de la garde « le moteur ne se joint que par la porte » (`engine-door-check.mjs`) :
// du texte Rust entre, des listes sortent. Ni disque, ni git : tout s'éprouve hors ligne
// (`engine-door-check.test.mjs`).

/** Un fichier d'essais : jamais compilé dans l'app, hors du relevé. */
export const TEST_FILE = /(^|\/)(tests?|testing)\/|_tests\/|(^|[_/])tests?(_[a-z_]+)?\.rs$|_tests\.rs$|test_kit\.rs$/;

/** Les commentaires de ligne retirés, les lignes gardées (les numéros de ligne restent justes). */
export function stripComments(text) {
  return text
    .split("\n")
    .map((line) => {
      // Un `//` dans une chaîne (« https:// ») n'ouvre pas un commentaire : on ne coupe qu'après un nombre pair de `"`.
      let quotes = 0;
      for (let index = 0; index < line.length - 1; index += 1) {
        if (line[index] === '"' && line[index - 1] !== "\\") quotes += 1;
        if (line[index] === "/" && line[index + 1] === "/" && quotes % 2 === 0) return line.slice(0, index);
      }
      return line;
    })
    .join("\n");
}

/**
 * Le texte COMPILÉ DANS L'APP : sans commentaires, sans les essais. Un module d'essais écrit dans le
 * fichier (`#[cfg(test)] mod tests { … }`) clôt le relevé — il vit au pied du fichier ; un élément
 * seul sous `#[cfg(test)]` (`mod tests;`, un `use`) est sauté, lui seulement.
 */
export function productionText(text) {
  const lines = stripComments(text).split("\n");
  const kept = [];
  for (let index = 0; index < lines.length; index += 1) {
    if (!/^\s*#\[cfg\((all\()?test\b/.test(lines[index])) {
      kept.push(lines[index]);
      continue;
    }
    let next = index + 1;
    while (next < lines.length && (/^\s*#\[/.test(lines[next]) || lines[next].trim() === "")) next += 1;
    if (/^\s*(pub(\([a-z]+\))?\s+)?mod\s+\w+\s*\{/.test(lines[next] ?? "")) break;
    // Un élément seul : sauté jusqu'à son `;` (ou jusqu'à la fin de son bloc d'une ligne).
    let end = next;
    while (end < lines.length - 1 && !/[;}]\s*$/.test(lines[end])) end += 1;
    for (let skipped = index; skipped <= end; skipped += 1) kept.push("");
    index = end;
  }
  return kept.join("\n");
}

/** L'accolade fermante qui répond à celle ouverte en `open` (-1 : aucune). */
function closingBrace(text, open) {
  let depth = 0;
  for (let index = open; index < text.length; index += 1) {
    if (text[index] === "{") depth += 1;
    else if (text[index] === "}") {
      depth -= 1;
      if (depth === 0) return index;
    }
  }
  return -1;
}

/** Les éléments d'une liste `{ a, b::{C, d}, self as e }`, à plat : leur chemin, et le nom qu'ils prennent ici. */
export function flattenUseNamed(prefix, body) {
  const items = [];
  let depth = 0;
  let current = "";
  const parts = [];
  for (const char of body) {
    if (char === "{") depth += 1;
    if (char === "}") depth -= 1;
    if (char === "," && depth === 0) {
      parts.push(current);
      current = "";
    } else current += char;
  }
  parts.push(current);
  for (const raw of parts) {
    const part = raw.trim();
    if (part === "") continue;
    const open = part.indexOf("{");
    if (open >= 0) {
      const inner = part.slice(open + 1, part.lastIndexOf("}"));
      const path = part.slice(0, open).replace(/::\s*$/, "").trim();
      items.push(...flattenUseNamed(path ? `${prefix}::${path}` : prefix, inner));
      continue;
    }
    const [name, alias] = part.split(/\s+as\s+/).map((word) => word.trim());
    const path = `${prefix}::${name}`;
    items.push({ path, local: alias ?? (name === "self" ? prefix.split("::").pop() : name.split("::").pop()) });
  }
  return items;
}

/** Les mêmes, leurs chemins seulement. */
export function flattenUse(prefix, body) {
  return flattenUseNamed(prefix, body).map((item) => item.path);
}

/**
 * Ce qu'un nom EST, à sa seule écriture : un type (`OutageView`), une constante (`CROSSFADE_MAX_S`),
 * un module pris entier (`self`, `*`), ou une règle — une fonction ou un module de fonctions
 * (`media_clock`, `profile_merge`) : dans les deux cas, pas un type de données.
 */
export function kindOf(path) {
  const last = path.split("::").pop();
  if (last === "self" || last === "*") return "module";
  if (/^[A-Z][A-Z0-9_]*$/.test(last) && last.length > 1) return "constante";
  if (/^[A-Z]/.test(last)) return "type";
  return "règle";
}

/** Chaque chemin `<root>::…` nommé dans le texte (déjà réduit à ce qui est compilé), avec sa ligne. */
export function pathsUnder(text, root) {
  const found = [];
  const pattern = new RegExp(`\\b${root}((?:::[A-Za-z_][A-Za-z0-9_]*)+)(::\\{|::\\*)?`, "g");
  for (const match of text.matchAll(pattern)) {
    const line = text.slice(0, match.index).split("\n").length;
    const base = match[1].slice(2);
    if (match[2] === "::*") found.push({ path: `${base}::*`, line });
    else if (match[2] === "::{") {
      const open = match.index + match[0].length - 1;
      const close = closingBrace(text, open);
      if (close < 0) continue;
      for (const path of flattenUse(base, text.slice(open + 1, close))) found.push({ path, line });
    } else found.push({ path: base, line });
  }
  return found;
}

/** Les accès DIRECTS au moteur qui ne sont pas des types : une règle appelée hors de la porte. */
export function directRules(text) {
  return pathsUnder(productionText(text), "tentacle_core").filter((use) => kindOf(use.path) !== "type");
}

/** Ce que la façade réexporte du moteur et qui n'est pas un type : une règle offerte aux vues. */
export function facadeRules(text) {
  const production = productionText(text);
  const found = [];
  for (const match of production.matchAll(/\bpub\s+use\s+tentacle_core((?:::[A-Za-z_][A-Za-z0-9_]*)*)(::\{|::\*)?/g)) {
    const line = production.slice(0, match.index).split("\n").length;
    const base = match[1].replace(/^::/, "");
    let paths = [base];
    if (match[2] === "::*") paths = [`${base}::*`];
    else if (match[2] === "::{") {
      const open = match.index + match[0].length - 1;
      const close = closingBrace(production, open);
      paths = close < 0 ? [] : flattenUse(base, production.slice(open + 1, close));
    }
    for (const path of paths) if (kindOf(path) !== "type") found.push({ path, line });
  }
  return found;
}

/** Les clés de stockage `tentacle_*` écrites en toutes lettres dans le code compilé. */
export function storageKeys(text) {
  const production = productionText(text);
  const found = [];
  for (const match of production.matchAll(/"(tentacle_[a-z0-9_]+)"/g)) {
    found.push({ key: match[1], line: production.slice(0, match.index).split("\n").length });
  }
  return found;
}

const NETWORK = [
  ["reqwest", /\breqwest\b/],
  ["ureq", /\bureq::/],
  ["std::net", /\bstd::net::/],
  ["tokio::net", /\btokio::net::/],
  ["rusqlite", /\brusqlite::/],
  ["tungstenite", /\btungstenite\b/],
];

/** Les portes du réseau et des bases qu'un fichier ouvre lui-même, hors du moteur. */
export function networkUses(text) {
  const production = productionText(text);
  return NETWORK.filter(([, pattern]) => pattern.test(production)).map(([name]) => name);
}

/** Sous quel nom un fichier tient chaque chemin de `root` qu'il importe (`{ X, y as z }`, `X as y`). */
export function importsUnder(text, root) {
  const production = productionText(text);
  const found = [];
  for (const match of production.matchAll(new RegExp(`\\b${root}((?:::[A-Za-z_][A-Za-z0-9_]*)*)(?:::(\\{)|\\s+as\\s+(\\w+)|(?=\\s*;))`, "g"))) {
    const base = match[1].slice(2);
    if (match[2]) {
      const open = match.index + match[0].length - 1;
      const close = closingBrace(production, open);
      if (close > 0) {
        for (const item of flattenUseNamed(base, production.slice(open + 1, close))) {
          found.push({ path: item.path.replace(/^::/, ""), local: item.local });
        }
      }
    } else if (base) found.push({ path: base, local: match[3] ?? base.split("::").pop() });
  }
  return found;
}

/** Les règles d'un module tenu sous le nom `local` qu'un fichier emploie (`rules::family_place` → `family_place`). */
export function membersOf(text, local) {
  const production = productionText(text);
  const found = new Set();
  for (const match of production.matchAll(new RegExp(`(?<!::|\\w)${local}::(?:(\\w+)|(\\{[^}]*\\}))`, "g"))) {
    const names = match[1] ? [match[1]] : flattenUse("", match[2].slice(1, -1)).map((path) => path.replace(/^::/, ""));
    for (const name of names) if (name !== "self" && kindOf(name) !== "type") found.add(name);
  }
  return [...found].sort();
}

/** Ce qui est NOUVEAU (dans l'arbre, pas dans la liste) et ce qui est PÉRIMÉ (l'inverse). */
export function compare(found, allowed) {
  const have = new Set(found);
  const may = new Set(allowed);
  return {
    added: [...have].filter((entry) => !may.has(entry)).sort(),
    stale: [...may].filter((entry) => !have.has(entry)).sort(),
  };
}
