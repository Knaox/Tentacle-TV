/**
 * Parité de la lecture des statistiques avec le cœur Rust
 * (`core/crates/tentacle-core/src/community/stats_view/`) : le rythme, le
 * profil de spectateur, les niveaux de la grille, l'échelle « ronde ».
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import { analyzeRhythm, heatLevel, niceAxis } from "./insights";
import { viewerBadges } from "./badges";
import type { ViewingStats } from "../types/viewingStats";

/** Une grille de 168 cases, lundi 0 h en tête, à partir de quelques heures posées. */
function grid(cells: Array<[day: number, hour: number, seconds: number]>): number[] {
  const out = new Array<number>(168).fill(0);
  for (const [day, hour, seconds] of cells) out[day * 24 + hour] += seconds;
  return out;
}

const GRIDS: ParityInput<{ grid: number[] }>[] = [
  { name: "vide", input: { grid: grid([]) } },
  { name: "oiseau de nuit", input: { grid: grid([[0, 23, 7200], [1, 1, 5400], [2, 20, 1800]]) } },
  { name: "lève-tôt et week-end", input: { grid: grid([[5, 7, 3600], [6, 8, 3600], [6, 9, 3600], [2, 14, 600]]) } },
  { name: "égalités", input: { grid: grid([[0, 9, 3600], [1, 15, 3600], [2, 19, 3600], [3, 0, 3600]]) } },
  { name: "une seule case", input: { grid: grid([[4, 12, 42]]) } },
];

const base = (extra: Partial<ViewingStats> & { seconds?: number }) => ({
  totals: { seconds: extra.seconds ?? 36_000, measuredSeconds: 0, estimatedSeconds: 0, movies: 4, episodes: 0, series: 0, activeDays: 0 },
  rhythm: { grid: grid([[0, 23, 18_000], [5, 10, 9000], [6, 21, 9000]]) },
  split: { movieSeconds: 25_000, seriesSeconds: 8000, animeSeconds: 3000 },
  records: { biggestDay: null, longestStreak: { days: 9, from: "a", to: "b" }, binge: { seriesId: "s", seriesName: "Dark", episodes: 4, seconds: 12_000, date: "d" }, longestSession: null },
  topSeries: [{ name: "Dark", seconds: 16_000 }],
  genres: [0.3, 0.2, 0.15, 0.1, 0.1, 0.1].map((share, i) => ({ key: `g${i}`, label: `G${i}`, seconds: 0, share })),
  decades: [{ decade: 1990, seconds: 12_000 }, { decade: 1980, seconds: 12_000 }, { decade: 2010, seconds: 9000 }],
  listening: { languages: [{ key: "fr", label: "", seconds: 0, share: 0.5 }, { key: "en", label: "", seconds: 0, share: 0.3 }, { key: "ja", label: "", seconds: 0, share: 0.12 }] },
  origins: { countries: [0.4, 0.2, 0.15, 0.11, 0.05].map((share, i) => ({ key: `c${i}`, label: "", seconds: 0, share })) },
  ...extra,
});

const STATS = [
  { name: "un spectateur fourni", input: { stats: base({}) } },
  { name: "trop peu", input: { stats: base({ seconds: 3600 }) } },
  { name: "sans records", input: { stats: base({ records: { biggestDay: null, longestStreak: null, binge: null, longestSession: null } }) } },
];

describe("statistiques — parité", () => {
  parityCases("community/stats-rhythm.cases.json", GRIDS, ({ grid: g }) => {
    const max = Math.max(0, ...g);
    return { rhythm: analyzeRhythm(g), heat: g.map((v) => heatLevel(v, max)) };
  });
  parityCases(
    "community/stats-axis.cases.json",
    [0, -1, 0.4, 1, 3.7, 7.3, 9.99, 10, 26, 48.5, 123, 1000.2].map((max) => ({ name: `max ${max}`, input: { max } })),
    ({ max }) => niceAxis(max),
  );
  parityCases("community/stats-badges.cases.json", STATS, ({ stats }) => {
    const s = stats as unknown as ViewingStats;
    return viewerBadges(s, undefined, analyzeRhythm(s.rhythm.grid));
  });
});
