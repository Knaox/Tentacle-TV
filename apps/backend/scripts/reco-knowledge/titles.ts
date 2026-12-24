/**
 * Les titres que décrit le savoir figé du moteur (services/reco/knowledge) : les plus
 * votés de TMDB, par grandes familles — un critère public et neutre, le goût de
 * personne. Sort `data/reco-knowledge/titles.tsv`, une ligne par titre.
 *
 *   npx tsx scripts/reco-knowledge/titles.ts      (clé TMDB de la base)
 */
import { mkdirSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import { initPrisma } from "../../src/services/db";
import { detectAppState } from "../../src/services/configStore";
import { tmdbFetch } from "../../src/services/tmdb/client";

type MediaType = "movie" | "tv";
const votes = { sort_by: "vote_count.desc", include_adult: "false" };

/** [type, pages de vingt, filtres] */
const FAMILIES: Array<[MediaType, number, Record<string, string>]> = [
  ["movie", 125, {}],
  ["movie", 14, { with_original_language: "fr" }],
  ["movie", 14, { with_genres: "27" }],
  ["movie", 12, { "primary_release_date.lte": "1979-12-31" }],
  ["movie", 6, { with_original_language: "ko" }],
  ["movie", 8, { with_original_language: "ja" }],
  ["movie", 5, { with_genres: "10752" }],
  ["movie", 10, { "primary_release_date.gte": "2024-06-01" }],
  ["tv", 60, {}],
  ["tv", 22, { with_genres: "16", with_original_language: "ja" }],
  ["tv", 8, { with_original_language: "ko" }],
  ["tv", 5, { with_original_language: "fr" }],
  ["tv", 10, { with_origin_country: "GB" }],
  ["tv", 4, { with_genres: "10762" }],
  ["tv", 8, { "first_air_date.gte": "2024-06-01" }],
  ["tv", 3, { with_origin_country: "DK|SE|NO|FI|IS" }],
];

/** Chaque cinéma du monde a sa part : au seul nombre de votes de TMDB, l'Inde comptait deux
 *  titres, et qui ne regarde que ce cinéma était moins bien conseillé qu'avant. */
const WORLD: Array<[MediaType, number, string]> = [
  ["movie", 11, "hi"], ["movie", 4, "ta"], ["movie", 4, "te"], ["movie", 3, "ml"], ["movie", 7, "es"], ["movie", 7, "it"], ["movie", 5, "de"],
  ["movie", 4, "pt"], ["movie", 4, "tr"], ["movie", 5, "zh"], ["movie", 4, "cn"], ["movie", 3, "ru"], ["movie", 3, "sv"], ["movie", 3, "da"],
  ["movie", 2, "no"], ["movie", 2, "pl"], ["movie", 2, "th"], ["movie", 2, "fa"], ["movie", 2, "ar"], ["movie", 1, "nl"], ["movie", 1, "id"],
  ["tv", 4, "es"], ["tv", 3, "tr"], ["tv", 3, "zh"], ["tv", 2, "it"], ["tv", 2, "de"], ["tv", 2, "pt"], ["tv", 2, "hi"], ["tv", 1, "th"], ["tv", 1, "he"], ["tv", 1, "pl"],
];
for (const [type, pages, language] of WORLD) FAMILIES.push([type, pages, { with_original_language: language }]);

interface Raw {
  id: number;
  title?: string;
  name?: string;
  release_date?: string;
  first_air_date?: string;
  original_language?: string;
  original_title?: string;
  original_name?: string;
  vote_count?: number;
}

async function main(): Promise<void> {
  if (!(await initPrisma())) throw new Error("base indisponible");
  await detectAppState();
  const today = new Date().toISOString().slice(0, 10);
  const calls = FAMILIES.flatMap(([type, pages, filter]) => Array.from({ length: pages }, (_, i) => ({ type, page: String(i + 1), filter })));
  const seen = new Map<string, { line: string; votes: number }>();
  await Promise.all(calls.map(async ({ type, page, filter }) => {
    const cap = type === "movie" ? "primary_release_date.lte" : "first_air_date.lte";
    const res = await tmdbFetch<{ results?: Raw[] }>(`/discover/${type}`, { [cap]: today, ...votes, ...filter, page }, { priority: "background" });
    for (const r of res.results ?? []) {
      const name = r.title ?? r.name ?? "";
      const original = r.original_title ?? r.original_name ?? "";
      const year = (r.release_date ?? r.first_air_date ?? "").slice(0, 4);
      if (!name || !year || (r.vote_count ?? 0) < 25) continue;
      seen.set(`${type}:${r.id}`, { votes: r.vote_count ?? 0, line: [`${type === "movie" ? "m" : "t"}${r.id}`, name, year, r.original_language ?? "", original !== name && /^[\u0000-\u024f]+$/.test(original) ? original : ""].join("\t") });
    }
  }));
  const out = resolve(__dirname, "../../data/reco-knowledge");
  mkdirSync(out, { recursive: true });
  const rows = [...seen.values()].sort((a, b) => b.votes - a.votes).map((r) => r.line);
  writeFileSync(resolve(out, "titles.tsv"), rows.join("\n") + "\n");
  console.log(`${rows.length} titres`);
}

main().then(() => process.exit(0), (err: unknown) => {
  console.error(err instanceof Error ? err.message : err);
  process.exit(1);
});
