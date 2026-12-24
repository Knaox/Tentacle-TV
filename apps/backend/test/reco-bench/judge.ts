/**
 * Le jugement À L'AVEUGLE : pour chaque profil, les titres servis par deux moteurs, mêlés et
 * battus, sans dire d'où ils viennent. Un juge les note de 0 à 3 au vu du seul historique ;
 * `noter` rend ensuite à chaque moteur ses notes.
 *
 *   pnpm bench:reco juger preparer <dossier> <avant> <après> [--prive <dossier>]
 *   pnpm bench:reco juger noter    <dossier> <avant> <après> [--prive <dossier>]
 */
import { createHash } from "node:crypto";
import { existsSync, mkdirSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import type { Persona } from "../../src/services/reco/bench/benchPersona";
import { getCachedMetaMany } from "../../src/services/tmdb/metaCache";
import type { ProfileResult } from "./etalonRun";
import { personaOf } from "./etalonRun";
import type { EtalonFiles } from "./etalonRun";

type Served = ProfileResult["served"];
const SLICES: Array<keyof Served> = ["premier", "quatorzieme", "page"];
const SAID: Record<string, string> = { loved: "A ADORÉ", watched: "a vu", abandoned: "a ABANDONNÉ", refused: "a REFUSÉ" };

function servedOf(dirs: string[], id: string): Served | null {
  for (const dir of dirs) {
    const file = join(dir, `${id}.json`);
    if (existsSync(file)) return (JSON.parse(readFileSync(file, "utf8")) as { served: Served }).served;
  }
  return null;
}

/** Le même ordre battu à chaque passage : il ne dépend que du profil et du titre, jamais du moteur. */
const shuffle = (id: string, keys: string[]) => [...keys].sort((a, b) => (createHash("sha1").update(id + a).digest("hex") < createHash("sha1").update(id + b).digest("hex") ? -1 : 1));

export async function prepareJudging(out: string, etalon: EtalonFiles, personas: readonly Persona[], dirsOf: (label: string) => string[], labels: [string, string]): Promise<void> {
  mkdirSync(out, { recursive: true });
  for (const profile of etalon.profiles) {
    const served = labels.map((l) => servedOf(dirsOf(l), profile.id));
    if (served.some((s) => !s)) continue;
    const persona = personaOf(profile, etalon.keyOf, personas);
    const refs = [...new Set([...persona.history.map((e) => e.key), ...served.flatMap((s) => SLICES.flatMap((k) => s![k].map((l) => l.split("|")[0])))])];
    const metas = await getCachedMetaMany(refs.map((k) => ({ mediaType: k.split(":")[0] as "movie" | "tv", tmdbId: Number(k.split(":")[1]) })), { includeExpired: true });
    // Le titre anglais et l'année de la fiche : le juge ne doit pas reconnaître un moteur à la langue de ses titres.
    const name = (k: string) => {
      const m = metas.get(k);
      return m ? `${m.title} (${m.year ?? "?"})${m.mediaType === "tv" ? " — série" : ""}` : k;
    };
    const known = new Set(readGrades(out, profile.id).keys());
    const keys = shuffle(profile.id, [...new Set(served.flatMap((s) => SLICES.flatMap((k) => s![k].map((l) => l.split("|")[0]))))]).filter((k) => !known.has(k));
    if (!keys.length) continue;
    const lines = [`# Spectateur ${profile.id}`, "", ...persona.history.map((e) => `- ${SAID[e.signal] ?? e.signal} : ${name(e.key)}${e.episodes ? ` (${e.episodes} épisodes)` : ""}`), "", "## Titres à noter", "", ...keys.map((k) => `${k}|${name(k)}`)];
    writeFileSync(join(out, `${profile.id}.a-noter.md`), lines.join("\n") + "\n");
  }
}

function readGrades(dir: string, id: string): Map<string, number> {
  const out = new Map<string, number>();
  if (!existsSync(dir)) return out;
  for (const file of readdirSync(dir).filter((f) => f.startsWith(`${id}.notes`))) {
    for (const line of readFileSync(join(dir, file), "utf8").split("\n")) {
      const m = /^((?:movie|tv):\d+)\|([0-3])/.exec(line.trim());
      if (m) out.set(m[1], Number(m[2]));
    }
  }
  return out;
}

/** Les notes rendues à chaque moteur : moyenne, part de bons conseils (2 et 3), part de « jamais » (0). */
export function gradeTable(dir: string, ids: string[], dirsOf: (label: string) => string[], labels: [string, string]): string {
  const head = SLICES.map((s) => ({ premier: "Pour vous, jour 1", quatorzieme: "Pour vous, jour 14", page: "tête des autres rangées" })[s]);
  const lines = [`| profil | ${head.join(" | ")} |`, `|${"---|".repeat(SLICES.length + 1)}`];
  const total: Record<string, number[][]> = {};
  const say = (g: number[]) => `${(g.reduce((s, x) => s + x, 0) / Math.max(1, g.length)).toFixed(2)} · ${Math.round((100 * g.filter((x) => x >= 2).length) / Math.max(1, g.length))} % bons · ${Math.round((100 * g.filter((x) => x === 0).length) / Math.max(1, g.length))} % jamais`;
  for (const id of ids) {
    const grades = readGrades(dir, id);
    const served = labels.map((l) => servedOf(dirsOf(l), id));
    if (!grades.size || served.some((s) => !s)) continue;
    const cells = SLICES.map((slice) => {
      const both = served.map((s) => s![slice].map((l) => grades.get(l.split("|")[0])).filter((g): g is number => g !== undefined));
      both.forEach((g, i) => ((total[slice] ??= [[], []])[i].push(...g)));
      return `${say(both[0])} → **${say(both[1])}**`;
    });
    lines.push(`| ${id} | ${cells.join(" | ")} |`);
  }
  lines.push(`| **ensemble** | ${SLICES.map((s) => (total[s] ? `${say(total[s][0])} → **${say(total[s][1])}**` : "—")).join(" | ")} |`);
  return lines.join("\n");
}
