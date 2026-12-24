/**
 * Des descriptions (`data/reco-knowledge/out-*.txt`, cf. CONSIGNE.md) aux fichiers
 * embarqués (`src/services/reco/knowledge/data/*.ts`) : lignes vérifiées, étiquettes de la
 * liste fermée seulement, parents reliés à TMDB par leur titre ET leur année — un parent
 * introuvable tombe, il ne se devine pas —, et la table mots-clés → étiquettes apprise des
 * titres décrits, pour ceux qui ne le sont pas.
 *
 *   npx tsx scripts/reco-knowledge/build.ts
 */
import { existsSync, readFileSync, readdirSync, writeFileSync } from "node:fs";
import { join, resolve } from "node:path";
import { initPrisma, getPrisma } from "../../src/services/db";
import { detectAppState } from "../../src/services/configStore";
import { tmdbFetch } from "../../src/services/tmdb/client";
import { getAllCachedMeta } from "../../src/services/tmdb/metaCache";
import { TMDB_KEYWORD_ANIME } from "../../src/services/reco/universes";
import { FACET_STOP_KEYWORDS } from "../../src/services/reco/facetWeights";

const WORK = resolve(__dirname, "../../data/reco-knowledge");
const OUT = resolve(__dirname, "../../src/services/reco/knowledge/data");
const KIN_MAX = 10;

interface Line {
  id: string;
  level: string;
  pace: string;
  audience: string;
  tags: string[];
  kin: string[];
}

const norm = (s: string) => s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase().replace(/&/g, "and").replace(/^the /, "").replace(/[^a-z0-9\u3040-\u9fff]+/g, "");

function allowedTags(): Set<string> {
  const text = readFileSync(join(__dirname, "CONSIGNE.md"), "utf8").split("## Étiquettes (liste fermée)")[1];
  return new Set(text.replace(/^(Ton|Promesse du récit) :/gm, "").split(/[,\n]/).map((s) => s.trim()).filter((s) => /^[a-z-]+$/.test(s)));
}

function parse(allowed: Set<string>): { lines: Line[]; unknown: number; dropped: Map<string, number> } {
  const lines = new Map<string, Line>();
  const dropped = new Map<string, number>();
  let unknown = 0;
  for (const file of readdirSync(WORK).filter((f) => /^out-.*\.txt$/.test(f)).sort()) {
    for (const raw of readFileSync(join(WORK, file), "utf8").split("\n")) {
      const [id, level, pace, audience, tags = "", kin = ""] = raw.trim().split("|").map((s) => s.trim());
      if (!/^[mt]\d+$/.test(id ?? "")) continue;
      if (level === "?" || !/^[0-4]$/.test(level ?? "") || !/^[0-2]$/.test(pace ?? "") || !/^[kftax]$/.test(audience ?? "")) {
        unknown++;
        continue;
      }
      const kept = tags.split(",").map((t) => t.trim()).filter((t) => {
        if (allowed.has(t)) return true;
        if (t) dropped.set(t, (dropped.get(t) ?? 0) + 1);
        return false;
      });
      lines.set(id, { id, level, pace, audience, tags: [...new Set(kept)].slice(0, 10), kin: kin.split(/;\s+/).map((k) => k.trim()).filter(Boolean) });
    }
  }
  return { lines: [...lines.values()], unknown, dropped };
}

interface Hit { id: number; title?: string; name?: string; original_title?: string; original_name?: string; release_date?: string; first_air_date?: string; vote_count?: number }

async function resolver(names: string[]): Promise<Map<string, string>> {
  const file = join(WORK, "kin-ids.json");
  const known: Record<string, string | null> = existsSync(file) ? JSON.parse(readFileSync(file, "utf8")) : {};
  const index = new Map<string, Array<{ key: string; year: number; votes: number }>>();
  const add = (type: string, name: string, key: string, year: number, votes: number) => {
    const k = `${type}|${norm(name)}`;
    const list = index.get(k);
    if (list) list.push({ key, year, votes });
    else index.set(k, [{ key, year, votes }]);
  };
  const rows = await getPrisma().$queryRawUnsafe<Array<{ mediaType: string; tmdbId: bigint; t: string; o: string; d: string; v: number }>>(
    `SELECT mediaType, tmdbId, coalesce(json_extract(payload,'$.title'), json_extract(payload,'$.name')) t, coalesce(json_extract(payload,'$.original_title'), json_extract(payload,'$.original_name')) o, coalesce(nullif(json_extract(payload,'$.release_date'),''), json_extract(payload,'$.first_air_date'), '') d, coalesce(json_extract(payload,'$.vote_count'),0) v FROM tmdb_meta_cache`
  );
  for (const r of rows) for (const n of new Set([r.t, r.o].filter(Boolean))) add(r.mediaType, n, `${r.mediaType}:${r.tmdbId}`, Number(String(r.d).slice(0, 4)), Number(r.v));
  for (const l of readFileSync(join(WORK, "titles.tsv"), "utf8").split("\n").filter(Boolean)) {
    const [id, name, year, , original] = l.split("\t");
    const type = id[0] === "m" ? "movie" : "tv";
    for (const n of [name, original].filter(Boolean)) add(type, n, `${type}:${id.slice(1)}`, Number(year), 1000);
  }
  const todo: string[] = [];
  for (const raw of names) {
    if (known[raw] !== undefined) continue;
    const m = /^(.*?)\s+\((\d{4})\)(\s+tv)?$/.exec(raw);
    if (!m) { known[raw] = null; continue; }
    const type = m[3] ? "tv" : "movie";
    const hit = (index.get(`${type}|${norm(m[1])}`) ?? []).filter((c) => Math.abs(c.year - Number(m[2])) <= 1).sort((a, b) => Math.abs(a.year - Number(m[2])) - Math.abs(b.year - Number(m[2])) || b.votes - a.votes)[0];
    if (hit) known[raw] = hit.key;
    else todo.push(raw);
  }
  console.log(`parents : ${names.length} titres distincts, ${todo.length} à chercher`);
  await Promise.all(todo.map(async (raw) => {
    const m = /^(.*?)\s+\((\d{4})\)(\s+tv)?$/.exec(raw)!;
    for (const type of m[3] ? (["tv", "movie"] as const) : (["movie", "tv"] as const)) {
      const res = await tmdbFetch<{ results?: Hit[] }>(`/search/${type}`, { query: m[1], include_adult: "false" }, { priority: "background" }).catch(() => null);
      const hit = (res?.results ?? [])
        .filter((h) => Math.abs(Number((h.release_date || h.first_air_date || "0").slice(0, 4)) - Number(m[2])) <= 1)
        .filter((h) => [h.title, h.name, h.original_title, h.original_name].some((n) => n && (norm(n) === norm(m[1]) || norm(n).startsWith(norm(m[1])))))
        .sort((a, b) => (b.vote_count ?? 0) - (a.vote_count ?? 0))[0];
      if (hit && (hit.vote_count ?? 0) >= 20) { known[raw] = `${type}:${hit.id}`; return; }
    }
    known[raw] = null;
  }));
  writeFileSync(file, JSON.stringify(known, null, 0));
  return new Map(Object.entries(known).filter((e): e is [string, string] => !!e[1]));
}

/** Mots-clés → étiquettes : ce qu'un mot-clé TMDB annonce plus souvent que le hasard. */
async function learnKeywords(lines: Line[]): Promise<{ text: string; count: number }> {
  const metas = new Map((await getAllCachedMeta()).map((m) => [`${m.mediaType === "movie" ? "m" : "t"}${m.tmdbId}`, m]));
  const seen = new Map<number, number>();
  const pair = new Map<string, number>();
  const base = new Map<string, number>();
  let total = 0;
  for (const l of lines) {
    const meta = metas.get(l.id);
    if (!meta) continue;
    total++;
    for (const t of l.tags) base.set(t, (base.get(t) ?? 0) + 1);
    for (const k of new Set(meta.keywords.map((x) => x.id))) {
      if (FACET_STOP_KEYWORDS.has(k) || k === TMDB_KEYWORD_ANIME) continue;
      seen.set(k, (seen.get(k) ?? 0) + 1);
      for (const t of l.tags) pair.set(`${k}|${t}`, (pair.get(`${k}|${t}`) ?? 0) + 1);
    }
  }
  const byKeyword = new Map<number, Array<{ tag: string; score: number }>>();
  for (const [key, n] of pair) {
    const [k, tag] = [Number(key.split("|")[0]), key.split("|")[1]];
    const count = seen.get(k)!;
    if (count < 4 || n < 3) continue;
    const share = n / (count + 3);
    const lift = share / ((base.get(tag) ?? 1) / total);
    if (share < 0.2 || lift < 3) continue;
    byKeyword.set(k, [...(byKeyword.get(k) ?? []), { tag, score: share }]);
  }
  const rows = [...byKeyword].sort((a, b) => a[0] - b[0]).map(([k, list]) => `${k}|${list.sort((a, b) => b.score - a.score).slice(0, 4).map((t) => `${t.tag}:${Math.round(t.score * 100)}`).join(",")}`);
  return { text: rows.join("\n"), count: rows.length };
}

const moduleOf = (name: string, what: string, body: string) => `// Généré par scripts/reco-knowledge/build.ts — ne pas retoucher à la main.\n/** ${what} */\nexport const ${name}: string = \`\n${body}\n\`;\n`;

async function main(): Promise<void> {
  if (!(await initPrisma())) throw new Error("base indisponible");
  await detectAppState();
  const { lines, unknown, dropped } = parse(allowedTags());
  console.log(`${lines.length} titres décrits, ${unknown} inconnus ; étiquettes hors liste : ${[...dropped].sort((a, b) => b[1] - a[1]).slice(0, 12).map(([t, n]) => `${t} ${n}`).join(", ") || "aucune"}`);
  const ids = await resolver([...new Set(lines.flatMap((l) => l.kin))]);
  let cited = 0;
  let found = 0;
  const render = (l: Line): string => {
    const own = l.id[0] === "m" ? `movie:${l.id.slice(1)}` : `tv:${l.id.slice(1)}`;
    const kin = [...new Set(l.kin.map((k) => ids.get(k)).filter((k): k is string => !!k && k !== own))].slice(0, KIN_MAX);
    cited += l.kin.length;
    found += kin.length;
    return [l.id.slice(1), l.level, l.pace, l.audience, l.tags.join(","), kin.map((k) => (k.startsWith("tv:") ? `t${k.slice(3)}` : k.slice(6))).join(",")].join("|");
  };
  const of = (type: string) => lines.filter((l) => l.id[0] === type).sort((a, b) => Number(a.id.slice(1)) - Number(b.id.slice(1))).map(render).join("\n");
  writeFileSync(join(OUT, "movies.ts"), moduleOf("MOVIES", "Films décrits : identifiant TMDB|exigence|rythme|public|étiquettes|parents.", of("m")));
  writeFileSync(join(OUT, "series.ts"), moduleOf("SERIES", "Séries décrites : identifiant TMDB|exigence|rythme|public|étiquettes|parents.", of("t")));
  const keywords = await learnKeywords(lines);
  writeFileSync(join(OUT, "keywords.ts"), moduleOf("KEYWORD_TAGS", "Mot-clé TMDB|étiquettes qu'il annonce, avec leur force (0-100).", keywords.text));
  console.log(`parents reliés : ${found} sur ${cited} ; ${keywords.count} mots-clés parlants`);
}

main().then(() => process.exit(0), (err: unknown) => {
  console.error(err);
  process.exit(1);
});
