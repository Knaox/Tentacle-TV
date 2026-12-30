import type { MediaItem, MediaStream } from "@tentacle-tv/shared";
import { paletteFromBlurHash, NEUTRAL_PALETTE, type ArtworkPalette } from "../../../../src/redesign/color/artworkPalette";
import { pinSkin } from "../../../../src/redesign/skin/artworkSkin";
import type { Skin } from "../../../../src/redesign/skin/skin";
import { BENCH_ORIGIN } from "../../control/benchRemote";
import { createBenchData, type BenchData } from "../benchData";
import { EMPTY_SNAPSHOT, type Snapshot, type SnapshotEntry } from "../snapshotFormat";
import { DEMO_EPISODES, DEMO_TITLES } from "./demoTitles";
import type { DemoTitle } from "./demoTypes";
import { DEMO_USERS, type DemoUser } from "./demoUsers";

/**
 * L'artefact « Mue TV » en données de banc : les scènes `lettre/<id de page>`
 * montrent les mêmes titres, les mêmes images et les mêmes couleurs que la
 * maquette, pour se poser côte à côte (`cabine.sh --compare`).
 *
 * `DEMO` est un `BenchData` comme un autre : `cardOf(DEMO, demoItem("spring"))`,
 * `heroOf`, `metaOf`… Les images viennent du dossier de l'artefact, hors dépôt,
 * servi par le relais (`/bench/demo/`, `BENCH_DEMO_DIR`).
 */

const TICKS_PER_MINUTE = 60 * 10_000_000;
const BY_ID = new Map(DEMO_TITLES.map((title) => [title.id, title]));

export function demoTitle(id: string): DemoTitle {
  const title = BY_ID.get(id);
  if (!title) throw new Error(`Titre absent de l'artefact : ${id}`);
  return title;
}

const file = (relative: string) => `${BENCH_ORIGIN}bench/demo/img/${relative}`;
/** Une image large (`img/b/`) : « spring », « cam2 »… */
export const demoImage = (name: string): string => file(`b/${name}.webp`);
/** L'affiche d'un titre. */
export const demoPoster = (id: string): string => file(`p/${id}.webp`);
/** Le portrait d'une personne de la famille, ou d'un personnage de la troupe. */
export const demoFace = (who: DemoUser | (string & {})): string =>
  file(`av/${who in DEMO_USERS ? DEMO_USERS[who as DemoUser].character : who}.webp`);

// La peau dessinée à la main dans l'artefact l'emporte sur celle que l'app tirerait de l'empreinte.
for (const title of DEMO_TITLES) {
  pinSkin(title.hash.poster, title.skin);
  if (title.hash.backdrop) pinSkin(title.hash.backdrop, title.skin);
}
export const demoSkin = (id: string): Skin => demoTitle(id).skin;
export const demoPalette = (id: string): ArtworkPalette => {
  const { hash } = demoTitle(id);
  return paletteFromBlurHash(hash.backdrop ?? hash.poster) ?? NEUTRAL_PALETTE;
};

/** Les flux qu'il faudrait au fichier pour que l'app écrive ces étiquettes. */
function streamsOf(quality: readonly string[]): MediaStream[] {
  const has = (word: string) => quality.some((label) => label.includes(word));
  const audio = (language: string, index: number) => ({ Type: "Audio", Index: index, Language: language, Codec: "eac3", Channels: 6, ...(has("Atmos") ? { Profile: "Dolby Digital Plus + Dolby Atmos" } : {}) });
  const tracks = has("Sans dialogue") ? [] : has("VF") ? [audio("fre", 1), audio("eng", 2)] : [audio("eng", 1)];
  return [
    { Type: "Video", Index: 0, Codec: "hevc", ...(has("4K") ? { Width: 3840, Height: 2160 } : { Width: 1920, Height: 1080 }), VideoRangeType: has("HDR") ? "HDR10" : "SDR" },
    ...tracks,
    ...(has("ST") ? [{ Type: "Subtitle", Index: 9, Language: "fre", Codec: "subrip" }] : []),
  ] as unknown as MediaStream[];
}

const hashes = (title: DemoTitle) => ({
  Primary: { p: title.hash.poster },
  ...(title.hash.backdrop ? { Backdrop: { b: title.hash.backdrop } } : {}),
});

function entryOf(title: DemoTitle): SnapshotEntry {
  const played = title.watched ?? false;
  const item = {
    Id: title.id,
    Name: title.title,
    Type: title.kind === "series" ? "Series" : "Movie",
    Overview: title.overview,
    Genres: [...title.genres],
    ProductionYear: title.year,
    CommunityRating: title.rating,
    RunTimeTicks: Math.round(title.minutes * TICKS_PER_MINUTE),
    ...(title.kind === "series" ? { ChildCount: 1, RecursiveItemCount: DEMO_EPISODES.length } : {}),
    ImageTags: { Primary: "p" },
    BackdropImageTags: title.backdrops.length ? ["b"] : [],
    ImageBlurHashes: hashes(title),
    People: [
      ...title.director.split(", ").map((Name) => ({ Id: `person-${Name}`, Name, Type: "Director" })),
      ...(title.cary ? [{ Id: "person-Cary Grant", Name: "Cary Grant", Type: "Actor", Role: title.cary }] : []),
      ...(title.cast ?? []).map((Name) => ({ Id: `person-${Name}`, Name, Type: "Actor" })),
      ...(title.music ? [{ Id: `person-${title.music}`, Name: title.music, Type: "Composer" }] : []),
    ],
    MediaSources: [{ Id: title.id, Container: "mkv", MediaStreams: streamsOf(title.quality) }],
    MediaStreams: streamsOf(title.quality),
    UserData: { Played: played, PlayedPercentage: title.kind === "series" ? 0 : (title.percent ?? 0), IsFavorite: title.favorite ?? false, Likes: title.inList ?? false, PlayCount: played ? 1 : 0, PlaybackPositionTicks: Math.round((title.minutes * TICKS_PER_MINUTE * (title.percent ?? 0)) / 100) },
  } as unknown as MediaItem;
  return { item, images: { Primary: demoPoster(title.id), ...(title.backdrops.length ? { Backdrop: demoImage(title.backdrops[0]) } : {}) } };
}

const SERIES = "cam";
const SEASON = "cam-s1";
/** La reprise de Caminandes telle que l'Accueil la montre : l'épisode 3, sous l'image et la durée de la série. */
const RESUMED = "cam-reprise";

function episodeEntry(at: number): SnapshotEntry {
  const episode = DEMO_EPISODES[at];
  const series = demoTitle(SERIES);
  const done = episode.percent >= 100;
  const item = {
    Id: episode.id,
    Name: episode.title,
    Type: "Episode",
    Overview: episode.overview,
    ProductionYear: Number(episode.year),
    IndexNumber: episode.number,
    ParentIndexNumber: 1,
    SeriesId: SERIES,
    SeriesName: series.title,
    SeasonId: SEASON,
    SeasonName: "Saison 1",
    Genres: [...series.genres],
    CommunityRating: series.rating,
    RunTimeTicks: Math.round(episode.minutes * TICKS_PER_MINUTE),
    ImageTags: { Primary: "e" },
    ParentBackdropItemId: SERIES,
    ParentBackdropImageTags: ["b"],
    SeriesPrimaryImageTag: "p",
    ImageBlurHashes: hashes(series),
    MediaStreams: streamsOf(series.quality),
    MediaSources: [{ Id: episode.id, Container: "mkv", MediaStreams: streamsOf(series.quality) }],
    UserData: { Played: done, PlayedPercentage: done ? 0 : episode.percent, IsFavorite: false, PlayCount: done ? 1 : 0, PlaybackPositionTicks: done ? 0 : Math.round((episode.minutes * TICKS_PER_MINUTE * episode.percent) / 100) },
  } as unknown as MediaItem;
  return { item, images: { Primary: demoImage(episode.id) } };
}

function resumedEntry(): SnapshotEntry {
  const { item, images } = episodeEntry(2);
  const { minutes, backdrops, percent = 0 } = demoTitle(SERIES);
  const ticks = Math.round(minutes * TICKS_PER_MINUTE);
  return {
    item: { ...item, Id: RESUMED, RunTimeTicks: ticks, UserData: { ...item.UserData, PlaybackPositionTicks: Math.round((ticks * percent) / 100) } } as MediaItem,
    images: { ...images, Primary: demoImage(backdrops[0]) },
  };
}

/** Ce que chaque page de l'artefact montre, dans son ordre (`js/pages-*.js`). */
export const DEMO_LISTS = {
  /** La bande de l'Accueil : les reprises (« cam » : son troisième épisode, `DEMO.list("resume")`). */
  resume: ["spring", "cam", "tos", "cosmos", "sprite"],
  latestFilms: ["vertigo", "forbidden", "metropolis", "friday", "charade", "roman", "gojira", "nbnw", "notld"],
  latestShorts: ["charge", "sprite", "coffee", "spring", "cosmos", "tos", "sintel", "bbb"],
  homeList: ["coffee", "elephants", "vertigo", "nbnw"],
  becauseMetropolis: ["forbidden", "gojira", "tos", "elephants", "charge", "cosmos"],
  /** La bande de « Pour vous », et les raisons dans `DEMO_REASONS`. */
  forYou: ["charge", "sintel", "cosmos", "coffee", "elephants"],
  forYouHere: ["metropolis", "nbnw", "forbidden", "gojira", "roman"],
  forYouElsewhere: ["third", "sunset", "rashomon", "seven"],
  watchlist: ["vertigo", "nbnw", "metropolis", "charge", "coffee", "elephants", "sprite"],
  favorites: ["casablanca", "metropolis", "sintel", "bbb"],
} as const;

export const DEMO_REASONS: Readonly<Record<string, string>> = {
  charge: "94 % pour vous, parce que vous avez aimé Tears of Steel",
  sintel: "88 % pour vous, musique de Jan Morgenstern",
  cosmos: "86 % pour vous, du même réalisateur que vos favoris",
  coffee: "84 % pour vous, parce que vous aimez la romance",
  elephants: "81 % pour vous, parce que vous aimez la science-fiction",
};

/** Les titres de la bibliothèque, puis tous (les absents compris). */
export const DEMO_HERE: readonly DemoTitle[] = DEMO_TITLES.filter((title) => title.requested === undefined);
export { DEMO_TITLES, DEMO_EPISODES } from "./demoTitles";
export { DEMO_USERS, type DemoUser } from "./demoUsers";

const ids = (titles: readonly DemoTitle[]) => titles.map((title) => title.id);
const here = (library: DemoTitle["library"]) => ids(DEMO_HERE.filter((title) => title.library === library));
const EPISODE_IDS = DEMO_EPISODES.map((episode) => episode.id);
const FILMS = ids(DEMO_HERE.filter((title) => title.kind === "film"));

const SNAPSHOT: Snapshot = {
  ...EMPTY_SNAPSHOT,
  account: "artefact",
  items: {
    ...Object.fromEntries(DEMO_TITLES.map((title) => [title.id, entryOf(title)])),
    ...Object.fromEntries(EPISODE_IDS.map((id, at) => [id, episodeEntry(at)])),
    [RESUMED]: resumedEntry(),
  },
  lists: {
    ...EMPTY_SNAPSHOT.lists,
    movies: FILMS,
    series: [SERIES],
    episodes: EPISODE_IDS,
    resume: DEMO_LISTS.resume.map((id) => (id === SERIES ? RESUMED : id)),
    latest: [...DEMO_LISTS.latestFilms],
    favorites: [...DEMO_LISTS.favorites],
    watchlist: [...DEMO_LISTS.watchlist],
    watched: ["bbb", "cam2", "sintel", "cam1"],
  },
  seasons: { [SERIES]: [SEASON] },
  episodes: { [SEASON]: EPISODE_IDS },
  credits: { "person-Cary Grant": ids(DEMO_TITLES.filter((title) => title.cary)) },
  libraries: [
    { id: "films", name: "Films", collectionType: "movies" },
    { id: "courts", name: "Courts métrages", collectionType: "movies" },
    { id: "series", name: "Séries", collectionType: "tvshows" },
  ],
  latestByLibrary: { films: [...DEMO_LISTS.latestFilms], courts: [...DEMO_LISTS.latestShorts], series: [SERIES] },
  // « Films » compte tous les films, courts métrages compris, comme dans l'artefact (19 titres).
  catalog: { films: FILMS, courts: here("courts"), series: here("series") },
  profile: { name: DEMO_USERS.nora.name, image: demoFace("nora") },
};

const base = createBenchData(SNAPSHOT);

/** Les données de l'artefact, au format du banc. Aucun logo : l'artefact écrit les titres. */
export const DEMO: BenchData = {
  ...base,
  image: (id, type) => SNAPSHOT.items[id]?.images[type],
  imageFile: (relative) => relative,
};

export const demoItem = (id: string): MediaItem => {
  const item = DEMO.item(id);
  if (!item) throw new Error(`Élément absent de l'artefact : ${id}`);
  return item;
};

/** Les images à précharger avant la photo. */
export const demoImagesOf = (titles: readonly string[]): string[] =>
  titles.flatMap((id) => [demoPoster(id), ...(BY_ID.get(id)?.backdrops[0] ? [demoImage(demoTitle(id).backdrops[0])] : [])]);
