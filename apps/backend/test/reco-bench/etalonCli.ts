/**
 * `pnpm bench:reco etalon <étiquette> [--part reglage|a-part|a-part-2|a-part-3|titres|titres-a-part|prive]
 *    [--prive <dossier>] [--shard 1/4] [--warm] [--grande] [--bibliotheque-seule] [--savoir 0.5] [--offline]`
 * `pnpm bench:reco bilan <étiquette> [<étiquette de référence>]`
 *
 * Un passage par part (`--shard i/n`) : plusieurs processus se partagent les profils ;
 * chacun écrit ses résultats, `bilan` les réunit et les compare.
 */
import { createHash } from "node:crypto";
import { existsSync, readFileSync, readdirSync } from "node:fs";
import { join, resolve } from "node:path";
import type { Persona } from "../../src/services/reco/bench/benchPersona";
import { allKnowledge, setKnowledgeForTests } from "../../src/services/reco/knowledge/titleKnowledge";
import { loadLibrary } from "./harness";
import { ensureLibraryHolds, mediumLibrary } from "./composeLibrary";
import { loadEtalon, personaOf, runPairs, runProfile, writeReport } from "./etalonRun";
import type { ProfileResult } from "./etalonRun";
import { gradeTable, prepareJudging } from "./judge";

const ETALON = resolve(__dirname, "etalon");
const IDS = join(ETALON, "identifiants.json");
const REGLAGE = "profils-reglage.txt";
const A_PART = "profils-a-part.txt";
/** Écrit après que le premier lot a montré une faiblesse : la preuve qu'elle est corrigée ailleurs aussi. */
const A_PART_2 = "profils-a-part-2.txt";
const A_PART_3 = "profils-a-part-3.txt";

const option = (args: string[], name: string): string | undefined => {
  const at = args.indexOf(name);
  return at >= 0 ? args[at + 1] : undefined;
};

/** Le savoir figé réduit à une part de ses titres, tirée une fois pour toutes sur leur clé. */
function limitKnowledge(share: number): void {
  const keep = (key: string) => createHash("sha1").update(`savoir:${key}`).digest()[0] < share * 256;
  setKnowledgeForTests(new Map([...allKnowledge()].filter(([key]) => keep(key))));
}

export async function etalonCommand(args: string[], ctx: { root: string; library: string; personas: Persona[]; now: number }): Promise<void> {
  const label = args[0] ?? "base";
  const part = option(args, "--part") ?? "reglage";
  const [shard, shards] = (option(args, "--shard") ?? "1/1").split("/").map(Number);
  const mine = (i: number) => i % shards === shard - 1;
  const warm = args.includes("--warm");
  const dir = join(ctx.root, "etalon", label);
  const full = loadLibrary(ctx.library);
  // Un serveur réel a aussi des titres que le savoir figé ne décrit pas : `--savoir 0.5` en cache la moitié.
  const kept = option(args, "--savoir");
  if (kept !== undefined) limitKnowledge(Number(kept));
  const base = args.includes("--grande") ? full : mediumLibrary(full);
  const idsPrivate = option(args, "--prive");
  if (part.startsWith("titres")) {
    const held = part === "titres-a-part";
    let n = 0;
    const rows = await runPairs(ETALON, IDS, base, ctx.now, (_, heldOut) => heldOut === held && mine(n++), warm);
    writeReport(dir, `${part}.${shard}.json`, JSON.stringify(rows, null, 1));
    return;
  }
  const isPrivate = part === "prive";
  if (isPrivate && !idsPrivate) throw new Error("--prive <dossier> : le dossier des profils privés");
  const etalon = isPrivate
    ? await loadEtalon(idsPrivate!, readdirSync(idsPrivate!).filter((f) => f.endsWith(".txt")), join(idsPrivate!, "identifiants.json"))
    : await loadEtalon(ETALON, [part === "a-part" ? A_PART : part === "a-part-2" ? A_PART_2 : part === "a-part-3" ? A_PART_3 : REGLAGE], IDS);
  // Ce qu'un profil a regardé, il l'a regardé ici : ses titres sont dans la bibliothèque.
  const library = await ensureLibraryHolds(base, etalon.profiles.flatMap((p) => personaOf(p, etalon.keyOf, ctx.personas).history.map((e) => e.key)));
  const population = ctx.personas;
  const only = option(args, "--profil");
  for (const profile of etalon.profiles.filter((p, i) => (only ? p.id === only : mine(i)))) {
    const persona = personaOf(profile, etalon.keyOf, ctx.personas);
    const { result } = await runProfile(etalon, profile, persona, library, population, ctx.now, { warm, includeVigie: !args.includes("--bibliotheque-seule") });
    const { report, ...numbers } = result;
    // Un rapport privé reste à côté de son étalon, hors du dépôt.
    const out = isPrivate ? join(idsPrivate!, "rapports", label) : dir;
    writeReport(out, `${profile.id}.md`, report);
    writeReport(out, `${profile.id}.json`, JSON.stringify({ part, ...numbers }));
    console.log(`${profile.id} : ${numbers.hits30.toFixed(1)}/30 conseils, ${numbers.intruders30.toFixed(1)} intrus`);
  }
}

/** Le jugement à l'aveugle (cf. judge) : `juger preparer|noter <dossier> <avant> <après>`. */
export async function judgeCommand(args: string[], ctx: { root: string; personas: Persona[] }): Promise<void> {
  const [step, out, before, after] = args;
  const priv = option(args, "--prive");
  const labels: [string, string] = [before, after];
  const publicDirs = (l: string) => [join(ctx.root, "etalon", l)];
  const etalon = await loadEtalon(ETALON, [REGLAGE, A_PART, A_PART_2, A_PART_3], IDS);
  const own = priv ? await loadEtalon(priv, readdirSync(priv).filter((f) => f.endsWith(".txt")), join(priv, "identifiants.json")) : null;
  const dirsOf = (l: string) => [...publicDirs(l), ...(priv ? [join(priv, "rapports", l)] : [])];
  if (step === "preparer") {
    await prepareJudging(out, etalon, ctx.personas, dirsOf, labels);
    if (own) await prepareJudging(out, own, ctx.personas, dirsOf, labels);
    return;
  }
  const part = option(args, "--part");
  const file = ({ reglage: REGLAGE, "a-part": A_PART, "a-part-2": A_PART_2, "a-part-3": A_PART_3 } as Record<string, string>)[part ?? ""];
  const chosen = file ? await loadEtalon(ETALON, [file], IDS) : etalon;
  const ids = [...(own && !part?.startsWith("a-part") ? own.profiles : []), ...chosen.profiles].map((p) => p.id);
  console.log(gradeTable(out, ids, dirsOf, labels));
}

type Row = Omit<ProfileResult, "report"> & { part: string };

function readRows(dirs: string[]): Row[] {
  return dirs.flatMap((dir) => (existsSync(dir) ? readdirSync(dir).filter((f) => f.endsWith(".json") && !f.startsWith("titres")).map((f) => JSON.parse(readFileSync(join(dir, f), "utf8")) as Row) : []));
}

const COLUMNS: Array<[string, (r: Row) => number, number]> = [
  ["vivier %", (r) => (100 * r.adviceInPool) / Math.max(1, r.adviceTotal), 0],
  ["rang méd.", (r) => r.medianRank ?? 2000, 0],
  ["class. 30", (r) => r.rankHits30, 1],
  ["J1 top10", (r) => r.day1Hits10, 1],
  ["top10", (r) => r.hits10, 1],
  ["top30", (r) => r.hits30, 1],
  ["intrus30", (r) => r.intruders30, 1],
  ["page", (r) => r.pageHits, 1],
  ["intrus page", (r) => r.pageIntruders, 1],
  ["biblio %", (r) => 100 * (r.libraryShare ?? 0), 0],
];

/** Le tableau d'un passage, et l'écart à une référence s'il y en a une. */
export function summary(args: string[], root: string): string {
  const [label, reference] = args.filter((a, i) => !a.startsWith("--") && args[i - 1] !== "--prive");
  const priv = option(args, "--prive");
  const dirsOf = (l: string) => [join(root, "etalon", l), ...(priv ? [join(priv, "rapports", l)] : [])];
  const rows = readRows(dirsOf(label));
  const before = new Map(reference ? readRows(dirsOf(reference)).map((r) => [r.id, r]) : []);
  const cell = (r: Row, [, get, digits]: (typeof COLUMNS)[number]) => {
    const old = before.get(r.id);
    return `${old ? `${get(old).toFixed(digits)}→` : ""}${get(r).toFixed(digits)}`;
  };
  const lines = [`| profil | ${COLUMNS.map((c) => c[0]).join(" | ")} |`, `|${"---|".repeat(COLUMNS.length + 1)}`];
  for (const part of ["prive", "reglage", "a-part", "a-part-2", "a-part-3"]) {
    const list = rows.filter((r) => r.part === part);
    if (!list.length) continue;
    for (const r of list) lines.push(`| ${r.id} | ${COLUMNS.map((c) => cell(r, c)).join(" | ")} |`);
    const avg = (src: Row[], get: (r: Row) => number) => src.reduce((s, r) => s + get(r), 0) / Math.max(1, src.length);
    const olds = list.map((r) => before.get(r.id)).filter((r): r is Row => !!r);
    lines.push(`| **${part}** | ${COLUMNS.map(([, get, d]) => `**${olds.length ? `${avg(olds, get).toFixed(d)}→` : ""}${avg(list, get).toFixed(d)}**`).join(" | ")} |`);
  }
  for (const part of ["titres", "titres-a-part"]) {
    const read = (l: string) => {
      const dir = join(root, "etalon", l);
      return existsSync(dir) ? readdirSync(dir).filter((f) => f.startsWith(`${part}.`)).flatMap((f) => JSON.parse(readFileSync(join(dir, f), "utf8")) as Array<{ hits10: number; hits20: number; total: number; inPool: number; intruders: string[] }>) : [];
    };
    const say = (list: ReturnType<typeof read>) => {
      const sum = (get: (r: (typeof list)[number]) => number) => list.reduce((s, r) => s + get(r), 0) / Math.max(1, list.length);
      return `${list.length} titres : ${sum((r) => r.hits10).toFixed(2)} conseils dans les 10, ${sum((r) => r.hits20).toFixed(2)} dans les 20 (sur ${sum((r) => r.total).toFixed(1)}, ${sum((r) => r.inPool).toFixed(1)} au vivier), ${sum((r) => r.intruders.length).toFixed(2)} intrus`;
    };
    if (read(label).length) lines.push("", `**${part}** — ${reference && read(reference).length ? `avant : ${say(read(reference))} ; après : ` : ""}${say(read(label))}`);
  }
  const causes: Record<string, number> = {};
  for (const r of rows) for (const [k, n] of Object.entries(r.causes)) causes[k] = (causes[k] ?? 0) + n;
  lines.push("", `Causes : ${Object.entries(causes).sort((a, b) => b[1] - a[1]).map(([k, n]) => `${k} ${n}`).join(", ")}`);
  return lines.join("\n");
}
