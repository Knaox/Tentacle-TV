// Les INTENTIONS de la porte, relues dans le Rust du moteur (`engine-door-check.mjs`) : du texte
// entre, l'ensemble « domaine.type » sort (`playback.describeProblem`). Pur, éprouvé hors ligne.
//
// La forme lue est celle de `door/message.rs` : `Intent` réunit un enum par domaine, un enum
// `#[serde(untagged)]` réunit des sujets, une variante `#[serde(untagged)]` y ajoute un sujet ; toute
// autre variante est une intention, au nom que serde lui donne (`rename`, sinon `rename_all`).
import { productionText } from "./engine-door-lib.mjs";

const PAIRS = { "(": ")", "[": "]", "{": "}", "<": ">" };

/** La position qui referme le crochet ouvert en `open` (les textes entre guillemets sont sautés). */
function closing(text, open) {
  const end = PAIRS[text[open]];
  let depth = 0;
  for (let index = open; index < text.length; index += 1) {
    if (text[index] === '"') {
      index = text.indexOf('"', index + 1);
      if (index < 0) return -1;
    } else if (text[index] === text[open]) depth += 1;
    else if (text[index] === end) {
      depth -= 1;
      if (depth === 0) return index;
    }
  }
  return -1;
}

/** Les attributs `#[…]` qui précèdent un élément, à partir de `from` : leur texte, et où il commence. */
function attributes(text, from) {
  let at = from;
  let found = "";
  for (;;) {
    while (/\s/.test(text[at] ?? "")) at += 1;
    if (text[at] !== "#") return { found, at };
    const end = closing(text, at + 1);
    if (end < 0) return { found, at };
    found += text.slice(at, end + 1);
    at = end + 1;
  }
}

/** Les variantes du corps d'un enum : nom, attributs, contenu entre parenthèses (`null` : aucun). */
export function variantsOf(body) {
  const variants = [];
  let at = 0;
  while (at < body.length) {
    const { found, at: start } = attributes(body, at);
    const name = /^\w+/.exec(body.slice(start))?.[0];
    if (!name) break;
    let end = start + name.length;
    while (/\s/.test(body[end] ?? "")) end += 1;
    let content = null;
    if (body[end] === "(" || body[end] === "{") {
      const close = closing(body, end);
      if (body[end] === "(") content = body.slice(end + 1, close).trim();
      end = close + 1;
    }
    variants.push({ name, attributes: found, content });
    const comma = body.indexOf(",", end);
    at = comma < 0 ? body.length : comma + 1;
  }
  return variants;
}

/** Les enums d'intentions d'un fichier : leur nom, leurs attributs, leurs variantes. */
export function intentEnums(text) {
  const source = productionText(text);
  const enums = [];
  for (const match of source.matchAll(/^pub enum (\w*Intent\w*)\s*\{/gm)) {
    const open = match.index + match[0].length - 1;
    // Les attributs du conteneur : les lignes qui le précèdent, jusqu'à la première ligne vide.
    const before = source.slice(0, match.index).split(/\n\s*\n|\n\}\n/).pop() ?? "";
    enums.push({ name: match[1], attributes: before, variants: variantsOf(source.slice(open + 1, closing(source, open))) });
  }
  return enums;
}

const untagged = (attributes) => /#\[serde\([^\]]*\buntagged\b/.test(attributes);
const renamed = (attributes) => /#\[serde\([^\]]*\brename\s*=\s*"([^"]+)"/.exec(attributes)?.[1];
const camel = (name) => name[0].toLowerCase() + name.slice(1);
/** Le type porté : `Box<door::FooIntent>` → `FooIntent`. */
const carried = (content) => /(\w+)>*\s*$/.exec(content ?? "")?.[1];

/**
 * L'ensemble « domaine.type » de la porte. `files` : `[chemin, texte]` du moteur ; un nom d'enum
 * porté par deux domaines se résout dans le dossier de celui qui l'emploie.
 */
export function doorIntents(files) {
  const known = new Map();
  for (const [path, text] of files) {
    for (const found of intentEnums(text)) known.set(found.name, [...(known.get(found.name) ?? []), { ...found, path }]);
  }
  const top = (path) => path.split("/")[0];
  const resolve = (name, from) => {
    const all = known.get(name) ?? [];
    return all.find((found) => top(found.path) === top(from)) ?? all[0];
  };
  const out = new Set();
  const walk = (domain, found) => {
    if (!found) return;
    const all = untagged(found.attributes);
    const named = /rename_all\s*=\s*"camelCase"/.test(found.attributes);
    for (const variant of found.variants) {
      if (all || untagged(variant.attributes)) walk(domain, resolve(carried(variant.content), found.path));
      else out.add(`${domain}.${renamed(variant.attributes) ?? (named ? camel(variant.name) : variant.name)}`);
    }
  };
  const root = known.get("Intent")?.[0];
  for (const variant of root?.variants ?? []) walk(camel(variant.name), resolve(carried(variant.content), root.path));
  return out;
}
