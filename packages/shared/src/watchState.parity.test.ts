/**
 * Parité de l'état de visionnage et du choix de la saison avec le cœur Rust
 * (`core/crates/tentacle-core/src/library/detail/`) : chaque cas est une
 * intention `library.*` telle que la porte la reçoit.
 */
import { describe } from "vitest";
import { parityCases, type ParityInput } from "@tentacle-tv/core/parity";
import type { MediaItem, UserItemData } from "./types/media";
import { formatEpisodeCode } from "./utils/episodeCode";
import { adjacentSeasonIds, resolveSeasonSelection } from "./utils/seasonSelection";
import {
  formatPosition, getNextEpisode, getNextEpisodeLabel, getProgressPercent, getWatchStatus, seriesPlayTarget,
  type NextEpisodeResult,
} from "./watchState";

const data = (extra: Partial<UserItemData>): UserItemData => ({ PlaybackPositionTicks: 0, PlayCount: 0, IsFavorite: false, Played: false, ...extra });
const ep = (n: number, user?: Partial<UserItemData>, extra: Partial<MediaItem> = {}): MediaItem =>
  ({ Id: `e${n}`, Name: `Épisode ${n}`, Type: "Episode", SeasonId: n <= 3 ? "s1" : "s2", ParentIndexNumber: n <= 3 ? 1 : 2, IndexNumber: n, ...(user ? { UserData: data(user) } : {}), ...extra }) as MediaItem;
const seen = (at?: string): Partial<UserItemData> => ({ Played: true, PlayCount: 1, ...(at ? { LastPlayedDate: at } : {}) });
const D1 = "2026-10-01T20:00:00.0000000Z";
const D2 = "2026-10-02T20:00:00.0000000Z";
const D3 = "2026-10-03T08:15:30.5000000Z";

const STATUS_ITEMS: MediaItem[] = [
  { Id: "a", Name: "A", Type: "Movie" } as MediaItem,
  { Id: "b", Name: "B", Type: "Movie", RunTimeTicks: 60_000_000_000, UserData: data({}) } as MediaItem,
  { Id: "c", Name: "C", Type: "Movie", RunTimeTicks: 60_000_000_000, UserData: data({ PlaybackPositionTicks: 15_000_000_000 }) } as MediaItem,
  { Id: "d", Name: "D", Type: "Movie", RunTimeTicks: 60_000_000_000, UserData: data({ PlaybackPositionTicks: 59_990_000_000, Played: true }) } as MediaItem,
  { Id: "e", Name: "E", Type: "Movie", RunTimeTicks: 3, UserData: data({ PlaybackPositionTicks: 1 }) } as MediaItem,
  { Id: "f", Name: "F", Type: "Movie", RunTimeTicks: 200, UserData: data({ PlaybackPositionTicks: 1 }) } as MediaItem,
  { Id: "g", Name: "G", Type: "Movie", RunTimeTicks: 100, UserData: data({ PlaybackPositionTicks: 900 }) } as MediaItem,
  { Id: "h", Name: "H", Type: "Movie", UserData: data({ PlaybackPositionTicks: 900 }) } as MediaItem,
  { Id: "i", Name: "I", Type: "Movie", RunTimeTicks: 0, UserData: data({ PlaybackPositionTicks: 900 }) } as MediaItem,
  { Id: "j", Name: "J", Type: "Movie", RunTimeTicks: 1000, UserData: data({ PlaybackPositionTicks: 5 }) } as MediaItem,
];

const SERIES: ParityInput<{ episodes: MediaItem[] }>[] = [
  { name: "aucun épisode", input: { episodes: [] } },
  { name: "rien de vu : commencer", input: { episodes: [ep(1), ep(2), ep(3)] } },
  { name: "sans données d'utilisateur ni numéros", input: { episodes: [ep(1, undefined, { ParentIndexNumber: undefined, IndexNumber: undefined })] } },
  { name: "un épisode entamé : continuer", input: { episodes: [ep(1, seen(D1)), ep(2, { PlaybackPositionTicks: 37_230_000_000, LastPlayedDate: D2 }), ep(3)] } },
  { name: "deux entamés : le plus récent", input: { episodes: [ep(1, { PlaybackPositionTicks: 5, LastPlayedDate: D2 }), ep(2, { PlaybackPositionTicks: 9, LastPlayedDate: D1 }), ep(3)] } },
  { name: "deux entamés à la même date : le dernier", input: { episodes: [ep(1, { PlaybackPositionTicks: 5, LastPlayedDate: D1 }), ep(2, { PlaybackPositionTicks: 9, LastPlayedDate: D1 })] } },
  { name: "deux entamés sans date : le dernier", input: { episodes: [ep(1, { PlaybackPositionTicks: 5 }), ep(2, { PlaybackPositionTicks: 9 }), ep(3)] } },
  { name: "un entamé déjà vu ne compte pas", input: { episodes: [ep(1, { ...seen(D1), PlaybackPositionTicks: 400 }), ep(2), ep(3)] } },
  { name: "vus dans l'ordre : le suivant", input: { episodes: [ep(1, seen(D1)), ep(2, seen(D2)), ep(3), ep(4)] } },
  { name: "un saut : on suit le dernier VU par date", input: { episodes: [ep(1, seen(D3)), ep(2), ep(3, seen(D1)), ep(4)] } },
  { name: "vus sans date : après le dernier de la liste", input: { episodes: [ep(1, seen()), ep(2), ep(3, seen()), ep(4)] } },
  { name: "date illisible : comme sans date", input: { episodes: [ep(1, seen("hier soir")), ep(2, seen("")), ep(3)] } },
  { name: "une date lisible parmi des illisibles", input: { episodes: [ep(1, seen(D1)), ep(2, seen("n'importe quoi")), ep(3), ep(4)] } },
  { name: "tout est vu : revoir depuis le premier", input: { episodes: [ep(1, seen(D1)), ep(2, seen(D2))] } },
  { name: "le dernier vu est le dernier épisode", input: { episodes: [ep(1), ep(2), ep(3, seen(D1))] } },
  { name: "dates avec décalage et sans fraction", input: { episodes: [ep(1, seen("2026-10-02T22:00:00+02:00")), ep(2, seen("2026-10-02T20:00:01Z")), ep(3), ep(4)] } },
];

const season = (id: string, index: number, user?: Partial<UserItemData>): MediaItem =>
  ({ Id: id, Name: id, Type: "Season", IndexNumber: index, ...(user ? { UserData: data(user) } : {}) }) as MediaItem;
const SEASONS = [season("s0", 0), season("s1", 1, { Played: true }), season("s2", 2, { PlayedPercentage: 40 }), season("s3", 3)];
const next = (seasonId: string | undefined): NextEpisodeResult => ({ type: "next", episode: { ...ep(5), SeasonId: seasonId } as MediaItem });
type SelectionInput = Parameters<typeof resolveSeasonSelection>[0];
const SELECTIONS: ParityInput<SelectionInput>[] = [
  { name: "saisons inconnues", input: { seasons: undefined } },
  { name: "aucune saison", input: { seasons: [] } },
  { name: "rien de plus : la première régulière", input: { seasons: SEASONS } },
  { name: "saison demandée, connue", input: { seasons: SEASONS, preferredSeasonId: "s3", watchState: next("s2") } },
  { name: "saison demandée, inconnue : celle de la reprise", input: { seasons: SEASONS, preferredSeasonId: "sx", watchState: next("s2") } },
  { name: "reprise dans une saison inconnue", input: { seasons: SEASONS, watchState: next("sx") } },
  { name: "reprise sans saison", input: { seasons: SEASONS, watchState: next(undefined) } },
  { name: "tout est vu : la première régulière", input: { seasons: SEASONS, watchState: { type: "completed", first: ep(1) } } },
  { name: "état en attente : la saison provisoire", input: { seasons: SEASONS, watchPending: true } },
  { name: "état en attente, sans provisoire", input: { seasons: SEASONS, watchPending: true, provisional: false } },
  { name: "état en attente, saison demandée", input: { seasons: SEASONS, watchPending: true, preferredSeasonId: "s1" } },
  { name: "provisoire : la dernière touchée est vue en entier → la suivante", input: { seasons: [season("s1", 1, { Played: true }), season("s2", 2, { Played: true, PlayedPercentage: 100 }), season("s3", 3)], watchPending: true } },
  { name: "provisoire : la dernière saison vue en entier → la première", input: { seasons: [season("s1", 1), season("s2", 2, { Played: true })], watchPending: true } },
  { name: "provisoire : rien de touché", input: { seasons: [season("s0", 0, { Played: true }), season("s1", 1), season("s2", 2)], watchPending: true } },
  { name: "que des spéciaux", input: { seasons: [season("s0", 0), season("sp", 0)], watchState: { type: "start", episode: ep(1) } } },
  { name: "reprise d'un épisode entamé", input: { seasons: SEASONS, watchState: { type: "continue", episode: { ...ep(2), SeasonId: "s3" } as MediaItem, positionTicks: 12 } } },
];

describe("fiche — état de visionnage et saisons — parité", () => {
  parityCases("library/watch-status.cases.json", [{ name: "statut et avancement", input: { items: STATUS_ITEMS } }], ({ items }) =>
    items.map((item) => ({ status: getWatchStatus(item.UserData), progressPercent: getProgressPercent(item) })));
  parityCases(
    "library/format-position.cases.json",
    [0, 9_999_999, 10_000_000, 590_000_000, 600_000_000, 35_990_000_000, 36_000_000_000, 37_230_000_000, 900_000_000_000].map((ticks) => ({ name: `${ticks} ticks`, input: { ticks } })),
    ({ ticks }) => formatPosition(ticks),
  );
  parityCases(
    "library/episode-code.cases.json",
    ([[1, 2], [12, 105], [0, 0], [null, 4], [3, null], [null, null], [undefined, 7]] as Array<[number | null | undefined, number | null | undefined]>)
      .map(([season, episode]) => ({ name: `saison ${String(season)}, épisode ${String(episode)}`, input: { season, episode } })),
    ({ season, episode }) => ({ padded: formatEpisodeCode(season, episode, { style: "padded" }), dot: formatEpisodeCode(season, episode) }),
  );
  parityCases("library/series-watch-state.cases.json", SERIES, ({ episodes }) => {
    const result = getNextEpisode(episodes);
    return { next: result, target: seriesPlayTarget(result), label: getNextEpisodeLabel(result) };
  });
  parityCases(
    "library/series-play-target.cases.json",
    ([null, undefined, { type: "completed" }, { type: "completed", first: ep(1) }, { type: "start", episode: ep(1) }, next("s1"), { type: "continue", episode: ep(2), positionTicks: 5 }] as Array<NextEpisodeResult | null | undefined>)
      .map((result, index) => ({ name: `cas ${index} — ${result ? result.type : String(result)}`, input: { result } })),
    ({ result }) => seriesPlayTarget(result),
  );
  parityCases("library/season-selection.cases.json", SELECTIONS, (input) => resolveSeasonSelection(input));
  parityCases(
    "library/adjacent-seasons.cases.json",
    ([[SEASONS, "s2"], [SEASONS, "s0"], [SEASONS, "s3"], [SEASONS, "sx"], [SEASONS, undefined], [undefined, "s1"], [[], "s1"], [SEASONS, ""]] as Array<[MediaItem[] | undefined, string | undefined]>)
      .map(([seasons, seasonId], index) => ({ name: `cas ${index} — saison ${String(seasonId)}`, input: { seasons, seasonId } })),
    ({ seasons, seasonId }) => adjacentSeasonIds(seasons, seasonId),
  );
});
