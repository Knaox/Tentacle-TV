/** Les titres de l'étalon (« Dark (2017) tv ») reliés à leur identifiant TMDB : cache d'abord, recherche ensuite, une fois pour toutes. */
import { existsSync, readFileSync, writeFileSync } from "node:fs";
import { getPrisma } from "../../src/services/db";
import { tmdbFetch } from "../../src/services/tmdb/client";
import { etalonTitleKey } from "../../src/services/reco/bench/benchEtalon";
import type { EtalonTitle } from "../../src/services/reco/bench/benchEtalon";
import { mapLimit } from "../../src/utils/mapLimit";

interface Hit {
  id: number;
  title?: string;
  name?: string;
  original_title?: string;
  original_name?: string;
  release_date?: string;
  first_air_date?: string;
  vote_count?: number;
}

const norm = (s: string) => s.normalize("NFD").replace(/[\u0300-\u036f]/g, "").toLowerCase().replace(/&/g, "and").replace(/[^a-z0-9\u3040-\u9fff]+/g, "");
const yearOf = (h: Hit) => Number((h.release_date || h.first_air_date || "0").slice(0, 4));
const near = (a: number | null, b: number) => a == null || Math.abs(a - b) <= 1;

async function search(t: EtalonTitle, type: "movie" | "tv"): Promise<Hit | null> {
  const res = await tmdbFetch<{ results?: Hit[] }>(`/search/${type}`, { query: t.title, include_adult: "false" }, { priority: "background" }).catch(() => null);
  const hits = (res?.results ?? []).filter((h) => near(t.year, yearOf(h)));
  const same = hits.filter((h) => [h.title, h.name, h.original_title, h.original_name].some((n) => n && norm(n) === norm(t.title)));
  return (same.length ? same : hits).sort((a, b) => (b.vote_count ?? 0) - (a.vote_count ?? 0))[0] ?? null;
}

export async function resolveTitles(titles: readonly EtalonTitle[], file: string): Promise<{ keyOf: (t: EtalonTitle) => string | null; missing: string[]; fuzzy: string[] }> {
  const known: Record<string, string | null> = existsSync(file) ? JSON.parse(readFileSync(file, "utf8")) : {};
  const wanted = new Map(titles.map((t) => [etalonTitleKey(t), t]));
  const todo = [...wanted].filter(([k]) => !(k in known));
  const fuzzy: string[] = [];
  if (todo.length) {
    const rows = await getPrisma().$queryRawUnsafe<Array<{ mediaType: string; tmdbId: bigint; t: string; o: string; d: string; v: number }>>(
      `SELECT mediaType, tmdbId, coalesce(json_extract(payload,'$.title'), json_extract(payload,'$.name')) t, coalesce(json_extract(payload,'$.original_title'), json_extract(payload,'$.original_name')) o, coalesce(nullif(json_extract(payload,'$.release_date'),''), json_extract(payload,'$.first_air_date'), '') d, coalesce(json_extract(payload,'$.vote_count'),0) v FROM tmdb_meta_cache`
    );
    const index = new Map<string, Array<{ key: string; year: number; votes: number }>>();
    for (const r of rows) {
      for (const name of new Set([r.t, r.o].filter(Boolean).map(norm))) {
        const k = `${r.mediaType}|${name}`;
        index.set(k, [...(index.get(k) ?? []), { key: `${r.mediaType}:${r.tmdbId}`, year: Number(String(r.d).slice(0, 4)), votes: Number(r.v) }]);
      }
    }
    await mapLimit(todo, 12, async ([k, t]) => {
      const cached = (index.get(`${t.mediaType}|${norm(t.title)}`) ?? []).filter((c) => near(t.year, c.year)).sort((a, b) => b.votes - a.votes)[0];
      if (cached) {
        known[k] = cached.key;
        return;
      }
      const other = t.mediaType === "tv" ? "movie" : "tv";
      let type: "movie" | "tv" = t.mediaType;
      let hit = await search(t, type);
      if (!hit) hit = await search(t, (type = other));
      known[k] = hit ? `${type}:${hit.id}` : null;
      if (hit && !(type === t.mediaType && [hit.title, hit.name, hit.original_title, hit.original_name].some((n) => n && norm(n) === norm(t.title)))) {
        fuzzy.push(`${k} → ${type}:${hit.id} ${hit.title ?? hit.name} (${yearOf(hit)})`);
      }
    });
    writeFileSync(file, JSON.stringify(Object.fromEntries(Object.entries(known).sort(([a], [b]) => (a < b ? -1 : 1))), null, 1));
  }
  return { keyOf: (t) => known[etalonTitleKey(t)] ?? null, missing: [...wanted.keys()].filter((k) => !known[k]), fuzzy };
}
