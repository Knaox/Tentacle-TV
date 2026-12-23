// Les JUSTIFICATIONS de la liste de la garde (`engine-door-allow.json`) : chaque chemin de côté dit
// comment un client qui n'a que la porte JSON obtient la même chose. Pur, éprouvé hors ligne.
import { compare } from "./engine-door-lib.mjs";

/** Les façons permises, par section : une règle a son intention, sinon une vraie raison de n'en pas avoir. */
const WAYS = {
  direct: ["intent", "wire", "desktop"],
  facade: ["intent", "wire", "desktop"],
  network: ["intent", "desktop", "adapter"],
  keys: ["intent", "desktop", "adapter"],
};
/** Une raison se lit : moins que cela n'explique rien. */
const MIN_REASON = 15;

const intentsOf = (how) => [how.intent ?? []].flat();

/** Ce qui cloche dans UNE justification (`null` : rien). */
export function problemOf(how, section, intents) {
  const ways = Object.keys(how ?? {});
  if (ways.length !== 1) return "sans justification (une seule clé : intent, wire, desktop ou adapter)";
  const [way] = ways;
  if (!WAYS[section].includes(way)) return `« ${way} » ne justifie pas une entrée de « ${section} »`;
  if (way === "intent") {
    const missing = intentsOf(how).filter((name) => !intents.has(name));
    if (intentsOf(how).length === 0) return "aucune intention nommée";
    return missing.length > 0 ? `intention inconnue du moteur : ${missing.join(", ")}` : null;
  }
  return typeof how[way] === "string" && how[way].length >= MIN_REASON ? null : `raison trop courte (« ${way} »)`;
}

/** Tout ce qui cloche dans la liste : `members` — section → entrée → règles prises dans le module. */
export function justificationProblems(allowed, members, intents) {
  const problems = [];
  for (const section of Object.keys(WAYS)) {
    for (const [entry, how] of Object.entries(allowed[section] ?? {})) {
      const say = (name, problem) => problem && problems.push(`[${section}] ${entry}${name} : ${problem}`);
      const used = members[section]?.get(entry);
      if (!used) {
        say("", problemOf(how, section, intents));
        continue;
      }
      const { added, stale } = compare(used, Object.keys(how.members ?? {}));
      for (const name of added) say(` › ${name}`, "NOUVEAU, une règle de plus prise dans ce module");
      for (const name of stale) say(` › ${name}`, "PÉRIMÉ, plus prise dans ce module");
      for (const [name, why] of Object.entries(how.members ?? {})) say(` › ${name}`, problemOf(why, section, intents));
    }
  }
  return problems;
}

/** Le compte des règles (`direct`, `facade`) par façon, chaque règle d'un module comptée. */
export function summary(allowed) {
  const counts = { intent: 0, wire: 0, desktop: 0 };
  for (const section of ["direct", "facade"]) {
    for (const how of Object.values(allowed[section] ?? {})) {
      for (const one of how.members ? Object.values(how.members) : [how]) counts[Object.keys(one)[0]] += 1;
    }
  }
  return `${counts.intent} règles par une intention, ${counts.wire} déjà dans une réponse, ${counts.desktop} propres au bureau`;
}
