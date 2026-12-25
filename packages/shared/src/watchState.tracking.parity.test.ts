/**
 * Parité de l'état de visionnage et de l'épisode suivant avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracking/watch_state.rs`) : les
 * mêmes entrées, les mêmes réponses — cas communs
 * `core/parity/playback/tracking.watchState.*`.
 *
 * Les épisodes ne portent ici que les champs que la règle LIT (ceux du cœur) :
 * la réponse rend l'épisode tel qu'il est entré.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MediaItem } from "./types/media";
import { formatEpisodeCode, type EpisodeCodeStyle } from "./utils/episodeCode";
import {
  formatPosition, getNextEpisode, getNextEpisodeLabel, getProgressPercent, getWatchStatus, seriesPlayTarget,
  type NextEpisodeResult,
} from "./watchState";

const T = 10_000_000;

interface EpisodeSpec {
  season?: number;
  episode?: number;
  played?: boolean;
  positionTicks?: number;
  playedAt?: string;
  runtimeTicks?: number;
  /** Sans `UserData` du tout. */
  bare?: boolean;
}

/** Un épisode réduit aux champs lus ; rien d'absent n'est écrit. */
function ep(id: string, spec: EpisodeSpec): MediaItem {
  const item: Record<string, unknown> = { Id: id, Type: "Episode" };
  if (spec.season !== undefined) item.ParentIndexNumber = spec.season;
  if (spec.episode !== undefined) item.IndexNumber = spec.episode;
  if (spec.season !== undefined) item.SeasonId = `season-${spec.season}`;
  if (spec.runtimeTicks !== undefined) item.RunTimeTicks = spec.runtimeTicks;
  if (!spec.bare) {
    const data: Record<string, unknown> = {};
    if (spec.positionTicks !== undefined) data.PlaybackPositionTicks = spec.positionTicks;
    if (spec.played !== undefined) data.Played = spec.played;
    if (spec.playedAt !== undefined) data.LastPlayedDate = spec.playedAt;
    item.UserData = data;
  }
  return item as unknown as MediaItem;
}

const series = (specs: EpisodeSpec[]): MediaItem[] =>
  specs.map((spec, index) => ep(`e${index + 1}`, { season: 1, episode: index + 1, ...spec }));

const D1 = "2026-08-20T10:00:00Z";
const D2 = "2026-08-29T10:00:00Z";
const D3 = "2026-08-29T11:00:00.1234567Z";
const UNSEEN: EpisodeSpec = { played: false, positionTicks: 0 };

interface NextInput {
  episodes: MediaItem[];
}

const NEXT_INPUTS: ParityInput<NextInput>[] = [
  { name: "aucun épisode", input: { episodes: [] } },
  { name: "rien de vu : on commence par le premier", input: { episodes: series([UNSEEN, UNSEEN, UNSEEN]) } },
  { name: "le 6 vu au milieu de trous : la suite, pas le premier trou", input: { episodes: series([UNSEEN, UNSEEN, UNSEEN, UNSEEN, UNSEEN, { played: true, playedAt: D2 }, UNSEEN, UNSEEN]) } },
  { name: "3 vu il y a longtemps, 6 vu aujourd'hui : 6 commande", input: { episodes: series([UNSEEN, UNSEEN, { played: true, playedAt: D1 }, UNSEEN, UNSEEN, { played: true, playedAt: D2 }, UNSEEN]) } },
  { name: "un épisode entamé l'emporte sur tout", input: { episodes: series([UNSEEN, { played: true, playedAt: D2 }, UNSEEN, UNSEEN, { played: false, positionTicks: 720 * T, playedAt: D3 }, UNSEEN]) } },
  { name: "deux épisodes entamés : le plus récent", input: { episodes: series([{ positionTicks: 100 * T, playedAt: D3 }, { positionTicks: 200 * T, playedAt: D1 }, UNSEEN]) } },
  { name: "deux épisodes entamés sans date : le dernier dans l'ordre", input: { episodes: series([{ positionTicks: 100 * T }, { positionTicks: 200 * T }, UNSEEN]) } },
  { name: "la fin d'une saison enchaîne sur la suivante", input: { episodes: [...series([UNSEEN, { played: true, playedAt: D2 }]), ep("s2e1", { season: 2, episode: 1, ...UNSEEN }), ep("s2e2", { season: 2, episode: 2, ...UNSEEN })] } },
  { name: "sans date, le dernier terminé dans l'ordre sert d'ancre", input: { episodes: series([UNSEEN, { played: true }, UNSEEN, { played: true }, UNSEEN, UNSEEN]) } },
  { name: "tout est vu : terminée, avec le premier pour revoir", input: { episodes: series([{ played: true, playedAt: D1 }, { played: true, playedAt: D2 }]) } },
  { name: "le dernier vu le plus récemment : terminée", input: { episodes: series([UNSEEN, UNSEEN, { played: true, playedAt: D2 }]) } },
  { name: "deux vus à la même date : le dernier dans l'ordre", input: { episodes: series([{ played: true, playedAt: D2 }, UNSEEN, { played: true, playedAt: D2 }, UNSEEN]) } },
  { name: "vu ET une position : il compte comme vu", input: { episodes: series([{ played: true, positionTicks: 50 * T, playedAt: D2 }, UNSEEN]) } },
  { name: "une date illisible vaut « sans date »", input: { episodes: series([{ played: true, playedAt: "jamais" }, { played: true, playedAt: "" }, UNSEEN]) } },
  { name: "une date d'avant 1970 ne compte pas comme une date", input: { episodes: series([{ played: true, playedAt: "1969-07-20T20:17:00Z" }, { played: true }, UNSEEN]) } },
  { name: "des épisodes sans UserData", input: { episodes: series([{ bare: true }, { bare: true }]) } },
  { name: "sans numéro de saison ni d'épisode", input: { episodes: [ep("a", { positionTicks: 3_725 * T }), ep("b", UNSEEN)] } },
  { name: "une position négative n'est pas une lecture entamée", input: { episodes: series([{ positionTicks: -5 }, UNSEEN]) } },
];

// Des séries tirées au sort (suite déterministe) : chaque épisode prend un état.
const STATES: EpisodeSpec[] = [
  UNSEEN, UNSEEN, { bare: true }, {},
  { played: true }, { played: true, playedAt: D1 }, { played: true, playedAt: D2 }, { played: true, playedAt: D3 },
  { played: true, playedAt: "pas une date" }, { played: true, positionTicks: 90 * T, playedAt: D1 },
  { played: false, positionTicks: 600 * T }, { played: false, positionTicks: 1_234 * T, playedAt: D2 },
  { positionTicks: 45 * T, playedAt: D3 }, { played: false, positionTicks: 3_700 * T, playedAt: "1970-01-01T00:00:00Z" },
];
// Park–Miller : le produit tient dans un flottant, et le module est premier.
let seed = 20261112;
const next = (bound: number): number => {
  seed = (seed * 48_271) % 2_147_483_647;
  return seed % bound;
};
// 180 tirages de un à six épisodes : chaque verdict y revient des dizaines de
// fois, et le fichier de cas reste sous 500 Ko.
for (let round = 0; round < 180; round++) {
  const length = 1 + next(6);
  // Peu d'épisodes touchés d'abord, puis de plus en plus.
  const density = 1 + (round % 5);
  const specs: EpisodeSpec[] = [];
  for (let index = 0; index < length; index++) {
    const state = next(6) < density ? STATES[2 + next(STATES.length - 2)] : UNSEEN;
    specs.push({ ...state, season: 1 + Math.floor(index / 3), episode: 1 + (index % 3), runtimeTicks: [1_500 * T, 0, 2_700 * T][next(3)] });
  }
  NEXT_INPUTS.push({
    name: `tirage ${round} : ${specs.map((s) => (s.bare ? "∅" : s.played ? "V" : (s.positionTicks ?? 0) > 0 ? "E" : "·")).join("")}`,
    input: { episodes: specs.map((spec, index) => ep(`r${round}e${index + 1}`, spec)) },
  });
}

// ── Les textes : position, code d'épisode, libellé ───────────────────────

const POSITIONS = [0, 1, 9_999_999, T, 59 * T, 60 * T, 61 * T, 599 * T, 3_599 * T, 3_600 * T, 3_661 * T, 36_000 * T, 86_399 * T, 360_000 * T, -1, -5 * T, -60 * T, -3_600 * T, 12.5 * T];

interface CodeInput {
  season: number | null;
  episode: number | null;
  style: EpisodeCodeStyle | null;
}
const NUMBERS: Array<number | null> = [null, 0, 1, 5, 9, 10, 12, 99, 100, 105, 1.5, -1];
const CODE_INPUTS: ParityInput<CodeInput>[] = [];
for (const season of NUMBERS) {
  for (const episode of NUMBERS) {
    const style = ([null, "dot", "padded"] as const)[CODE_INPUTS.length % 3];
    CODE_INPUTS.push({ name: `saison ${season}, épisode ${episode}, style ${style}`, input: { season, episode, style } });
  }
}

interface LabelInput {
  result: NextEpisodeResult | null;
}
const LABEL_EPISODES = [ep("x", { season: 2, episode: 5 }), ep("y", { season: 12, episode: 105 }), ep("z", {}), ep("w", { season: 0, episode: 0 })];
const LABEL_INPUTS: ParityInput<LabelInput>[] = [
  { name: "sans résultat", input: { result: null } },
  { name: "terminée, sans premier épisode", input: { result: { type: "completed" } } },
  { name: "terminée, avec le premier", input: { result: { type: "completed", first: LABEL_EPISODES[0] } } },
];
for (const episode of LABEL_EPISODES) {
  LABEL_INPUTS.push({ name: `commencer ${episode.Id}`, input: { result: { type: "start", episode } } });
  LABEL_INPUTS.push({ name: `suivant ${episode.Id}`, input: { result: { type: "next", episode } } });
  for (const positionTicks of [0, 59 * T, 754 * T, 3_725 * T]) {
    LABEL_INPUTS.push({ name: `continuer ${episode.Id} à ${positionTicks}`, input: { result: { type: "continue", episode, positionTicks } } });
  }
}

describe("état de visionnage — parité", () => {
  parityCases("playback/tracking.watchState.next.cases.json", NEXT_INPUTS, (input) => {
    const result = getNextEpisode(input.episodes);
    return {
      next: result,
      target: seriesPlayTarget(result),
      label: getNextEpisodeLabel(result),
      statuses: input.episodes.map((episode) => getWatchStatus(episode.UserData)),
      percents: input.episodes.map(getProgressPercent),
    };
  });

  parityCases("playback/tracking.watchState.position.cases.json", POSITIONS.map((ticks) => ({ name: `${ticks} ticks`, input: ticks })), formatPosition);

  parityCases("playback/tracking.watchState.code.cases.json", CODE_INPUTS, (input) =>
    formatEpisodeCode(input.season, input.episode, input.style ? { style: input.style } : undefined));

  parityCases("playback/tracking.watchState.label.cases.json", LABEL_INPUTS, (input) => ({
    target: seriesPlayTarget(input.result),
    label: input.result ? getNextEpisodeLabel(input.result) : null,
  }));
});
