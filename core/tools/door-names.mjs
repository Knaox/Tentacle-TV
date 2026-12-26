// Les NOMS de la porte, lus dans les types générés : une réponse porte le `type` de son intention, et ce
// qu'elle dit est sous `data`. C'est ce qui type `ask` (`packages/core/src/door.ts`) : une réponse rangée sous
// un autre nom y devient `mismatched_reply`, une charge hors de `data` se perd.
//
// Le bureau, typé en Rust, ne voit ni l'un ni l'autre : dix-sept intentions l'avaient fait (26/12/2026).
// `generated-check.mjs` l'appelle ; les essais du cœur contrôlent en plus chaque réponse réelle (`TestHost::ask`).
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";

/** Le corps d'un type, sans ses commentaires ni son en-tête ; `null` : pas un type généré. */
function bodyOf(directory, name) {
  const file = join(directory, `${name}.ts`);
  if (!existsSync(file)) return null;
  const text = readFileSync(file, "utf8").replace(/\/\*[\s\S]*?\*\//g, "").replace(/^import .*$/gm, "");
  return text.slice(text.indexOf("=", text.indexOf("export type")) + 1);
}

/** Les membres d'une union, coupés aux `|` de premier niveau. */
function members(body) {
  const out = [];
  let depth = 0;
  let current = "";
  let quoted = false;
  for (const char of body) {
    if (char === '"') quoted = !quoted;
    if (!quoted && "{(<[".includes(char)) depth += 1;
    if (!quoted && "})>]".includes(char)) depth -= 1;
    if (char === "|" && depth === 0 && !quoted) {
      out.push(current.trim());
      current = "";
    } else current += char;
  }
  return [...out, current.replace(/;\s*$/, "").trim()].filter(Boolean);
}

/** Les variantes d'un type et de ceux qu'il réunit : `type` → membre écrit. */
function variants(directory, name, found = new Map()) {
  const body = bodyOf(directory, name);
  if (body === null) return found;
  for (const member of members(body)) {
    const tag = /^\{\s*"type":\s*"([^"]+)"/.exec(member);
    if (tag) found.set(tag[1], member);
    else if (/^\w+$/.test(member)) variants(directory, member, found);
  }
  return found;
}

/** `domaine` → nom du type, d'après `Intent.ts` ou `Answer.ts`. */
const domains = (directory, name) =>
  new Map([...(bodyOf(directory, name) ?? "").matchAll(/"domain":\s*"(\w+)"\s*\}\s*&\s*(\w+)/g)].map((match) => [match[1], match[2]]));

/** Les écarts, un par ligne, et le nombre d'intentions lues (zéro : la garde ne lit plus rien). */
export function doorNameProblems(directory) {
  const answers = domains(directory, "Answer");
  const problems = [];
  let intents = 0;
  for (const [domain, intentName] of domains(directory, "Intent")) {
    const asked = variants(directory, intentName);
    const answered = variants(directory, answers.get(domain) ?? "");
    intents += asked.size;
    for (const type of asked.keys()) if (!answered.has(type)) problems.push(`${domain}.${type} : aucune réponse du même \`type\``);
    for (const [type, member] of answered) {
      if (!asked.has(type)) problems.push(`${domain}.${type} : une réponse sans intention du même \`type\``);
      if (!/^\{\s*"type":\s*"[^"]+",?\s*("data":[\s\S]*)?\}$/.test(member)) problems.push(`${domain}.${type} : la réponse porte autre chose que \`data\``);
    }
  }
  return { intents, problems };
}
