/**
 * Parité du choix de la saison avec le cœur Rust
 * (`core/crates/tentacle-core/src/playback/tracking/season_selection.rs`) :
 * les mêmes entrées, les mêmes réponses — cas communs
 * `core/parity/playback/tracking.seasonSelection.cases.json`.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MediaItem } from "../types/media";
import type { NextEpisodeResult } from "../watchState";
import { adjacentSeasonIds, resolveSeasonSelection, type SeasonSelectionInput } from "./seasonSelection";

interface Input {
  seasons: MediaItem[] | null;
  preferredSeasonId: string | null;
  watchState: NextEpisodeResult | null;
  watchPending: boolean | null;
  provisional: boolean | null;
  adjacentTo: string | null;
}

/** Une saison réduite aux champs lus. `played` / `percentage` absents : pas de `UserData`. */
function season(index: number | undefined, played?: boolean, percentage?: number): MediaItem {
  const item: Record<string, unknown> = { Id: `season-${index ?? "x"}` };
  if (index !== undefined) item.IndexNumber = index;
  if (played !== undefined || percentage !== undefined) {
    const data: Record<string, unknown> = {};
    if (played !== undefined) data.Played = played;
    if (percentage !== undefined) data.PlayedPercentage = percentage;
    item.UserData = data;
  }
  return item as unknown as MediaItem;
}

const episodeOf = (seasonIndex: number | string | undefined): MediaItem => {
  const item: Record<string, unknown> = { Id: `ep-${seasonIndex}` };
  if (seasonIndex !== undefined) item.SeasonId = typeof seasonIndex === "string" ? seasonIndex : `season-${seasonIndex}`;
  return item as unknown as MediaItem;
};

const SEASON_LISTS: Array<[string, MediaItem[] | null]> = [
  ["aucune liste", null],
  ["liste vide", []],
  ["spéciaux, 1 vue, 2, 3", [season(0), season(1, true), season(2, false), season(3, false)]],
  ["1 vue, 2 entamée à 90 %, 3 entamée à 40 %, 4", [season(0), season(1, true), season(2, false, 90), season(3, false, 40), season(4)]],
  ["1 et 2 vues, 3", [season(1, true), season(2, true), season(3)]],
  ["spéciaux, tout vu", [season(0), season(1, true), season(2, true)]],
  ["rien de vu", [season(0), season(1), season(2)]],
  ["spéciaux seuls", [season(0, true)]],
  ["spéciaux vus, saison 1 intacte", [season(0, true, 100), season(1, false, 0)]],
  ["saisons sans numéro", [season(undefined), season(undefined, true)]],
  ["une seule saison entamée", [season(1, false, 12.5)]],
  ["dans le désordre : 3 vue, 1, 2 entamée", [season(3, true), season(1), season(2, false, 50)]],
  ["dernière saison vue seule", [season(1), season(2), season(3, true)]],
  ["pourcentage sans « vu »", [season(1, undefined, 30), season(2)]],
  ["une saison sans identifiant, entamée", [{ IndexNumber: 1, UserData: { PlayedPercentage: 10 } } as unknown as MediaItem, season(2)]],
];
const WATCH_STATES: Array<[string, NextEpisodeResult | null]> = [
  ["état absent", null],
  ["terminée", { type: "completed" }],
  ["terminée avec premier", { type: "completed", first: episodeOf(1) }],
  ["continuer en saison 3", { type: "continue", episode: episodeOf(3), positionTicks: 1 }],
  ["suivant en saison 2", { type: "next", episode: episodeOf(2) }],
  ["commencer en saison 1", { type: "start", episode: episodeOf(1) }],
  ["épisode d'une saison inconnue", { type: "next", episode: episodeOf(9) }],
  ["épisode sans saison", { type: "start", episode: episodeOf(undefined) }],
  ["épisode à la saison vide", { type: "start", episode: episodeOf("") }],
];
const PREFERRED: Array<string | null> = [null, "season-2", "season-0", "season-9", ""];
const FLAGS: Array<[boolean | null, boolean | null]> = [[null, null], [true, null], [true, false], [true, true], [false, null], [false, false]];
const ADJACENT: Array<string | null> = [null, "season-1", "season-2", "season-3", "season-0", "season-9", ""];

const INPUTS: ParityInput<Input>[] = [];
for (const [listLabel, seasons] of SEASON_LISTS) {
  for (const [stateLabel, watchState] of WATCH_STATES) {
    for (let turn = 0; turn < 2; turn++) {
      const index = INPUTS.length;
      const preferredSeasonId = PREFERRED[(index + turn) % PREFERRED.length];
      const [watchPending, provisional] = FLAGS[(index + turn * 2) % FLAGS.length];
      const adjacentTo = ADJACENT[index % ADJACENT.length];
      INPUTS.push({
        name: `${listLabel} — ${stateLabel}, imposée ${JSON.stringify(preferredSeasonId)}, attente ${watchPending}, provisoire ${provisional}, voisines de ${JSON.stringify(adjacentTo)}`,
        input: { seasons, preferredSeasonId, watchState, watchPending, provisional, adjacentTo },
      });
    }
  }
}

describe("choix de la saison — parité", () => {
  parityCases("playback/tracking.seasonSelection.cases.json", INPUTS, (input) => {
    const selection: SeasonSelectionInput = { seasons: input.seasons ?? undefined };
    if (input.preferredSeasonId !== null) selection.preferredSeasonId = input.preferredSeasonId;
    if (input.watchState !== null) selection.watchState = input.watchState;
    if (input.watchPending !== null) selection.watchPending = input.watchPending;
    if (input.provisional !== null) selection.provisional = input.provisional;
    return {
      selection: resolveSeasonSelection(selection),
      adjacent: adjacentSeasonIds(input.seasons ?? undefined, input.adjacentTo ?? undefined),
    };
  });
});
