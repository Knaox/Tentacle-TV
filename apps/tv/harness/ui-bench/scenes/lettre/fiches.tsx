import { useMemo, type ReactElement } from "react";
import { useTranslation } from "react-i18next";
import { i18n, type MediaItem, type MyTitle } from "@tentacle-tv/shared";
import { oldestFirst, requestRowKey } from "@tentacle-tv/tv-core";
import type { CardModel } from "../../../../src/redesign/cards/cardTypes";
import { TrailerPreviewProvider } from "../../../../src/redesign/cards/trailerPreviewPort";
import { PersonView } from "../../../../src/redesign/screens/browse/PersonView";
import { DetailView, type DetailViewProps } from "../../../../src/redesign/screens/detail/DetailView";
import type { EpisodesModel } from "../../../../src/redesign/screens/detail/detailTypes";
import { GenreView } from "../../../../src/redesign/screens/library/GenreView";
import { RequestsView } from "../../../../src/redesign/screens/requests/RequestsView";
import { SeasonsSheet, type SeasonsSheetModel } from "../../../../src/redesign/screens/requests/SeasonsSheet";
import { headerModelOf, playLabelOf } from "../../../../src/redesignWiring/detail/detailModels";
import { creditsOf } from "../../../../src/redesignWiring/detail/detailPeople";
import { episodeModelOf } from "../../../../src/redesignWiring/detail/episodeModels";
import { STILL_READING } from "../../../../src/redesignWiring/vigie/arrivalModels";
import { requestItemModel } from "../../../../src/redesignWiring/vigie/requestModels";
import { DEMO, DEMO_EPISODES, DEMO_HERE, demoImage, demoItem, demoPalette, demoPoster, demoSkin, demoTitle } from "../../data/demo/demoData";
import { demoNav } from "../../data/demo/demoNav";
import { benchZone } from "../../data/demo/demoZone";
import { cardOf, yearOf } from "../../data/models";
import { wallOf } from "../../data/wallModels";
import type { BenchScene } from "../types";
import { lettre } from "./lettreScene";

/** Les pages 28 à 36, 38 : les fiches et les demandes, aux données de l'artefact et par les fonctions de l'app. */

const t = (key: string, options?: Record<string, unknown>) => i18n.t(key, options) as string;
const HOLD = () => undefined;
const ZONE = benchZone(DEMO);
const cardsOf = (ids: readonly string[], change?: (card: CardModel, id: string) => CardModel): CardModel[] =>
  ids.map((id) => {
    const card = cardOf(DEMO, demoItem(id), yearOf(demoItem(id)));
    return change ? change(card, id) : card;
  });

/** Les cartes qui s'ouvrent lisent leurs détails de la scène de la page. */
const WithZone = ({ children }: { children: ReactElement }) => <TrailerPreviewProvider zone={ZONE}>{children}</TrailerPreviewProvider>;

/** La collection de l'artefact (`OPENF`). */
const OPEN_FILMS = ["elephants", "bbb", "sintel", "tos", "cosmos", "coffee", "sprite", "charge"];

const similarTo = (id: string) =>
  DEMO_HERE.filter((title) => title.id !== id && title.kind === "film" && title.genres.some((genre) => demoTitle(id).genres.includes(genre)))
    .slice(0, 9)
    .map((title) => title.id);

function film(id: string): DetailViewProps {
  const item = demoItem(id);
  const { backdrops, library } = demoTitle(id);
  const extras = [["Bande-annonce", "VOSTFR"], ["Coulisses du tournage", "Extra"], ["Les effets visuels", "Extra"]] as const;
  return {
    nav: demoNav(""),
    skin: demoSkin(id),
    header: headerModelOf({ item, t, locale: i18n.language }),
    backdropUri: backdrops[0] ? demoImage(backdrops[0]) : undefined,
    posterUri: backdrops[0] ? undefined : demoPoster(id),
    actions: { play: playLabelOf(item, undefined, t), trailer: true, watchlist: false, favorite: false, watched: false, rating: { score: null } },
    credits: creditsOf(item, t),
    extras: backdrops.length > 1 ? extras.map(([title, subtitle], i) => ({ id: title, title, subtitle, imageUri: demoImage(backdrops[(i + 1) % backdrops.length]) })) : [],
    saga: library === "courts" ? { title: "Films ouverts Blender", summary: `${t("tvDetail:collectionOf", { films: t("media:sagaFilms", { count: 8 }) })}, ${t("media:sagaWatched", { count: 2 })}`, cards: cardsOf(OPEN_FILMS) } : null,
    similar: cardsOf(similarTo(id)),
    complete: true,
  };
}

const episodes = DEMO_EPISODES.map((episode) => episodeModelOf(demoItem(episode.id), demoImage(episode.id), t));
/** La série close en 2016, produite par Blender : ce que l'artefact écrit, et que ses données n'ont pas. */
const SERIES = { ...demoItem("cam"), EndDate: "2016-02-01T00:00:00Z", Status: "Ended", Studios: [{ Name: "Blender", Id: "blender" }] } as MediaItem;

function series(): DetailViewProps {
  const model: EpisodesModel = {
    seasons: [{ id: "s1", label: "Saison 1", episodeCount: 3 }],
    missing: [{ number: 2, label: "Saison 2", requestable: true, status: "" }, { number: 0, label: "Spéciaux", requestable: true, status: "" }],
    selectedSeasonId: "s1",
    episodes,
    anchorIndex: 0,
  };
  const resumed = demoItem("cam3");
  return {
    nav: demoNav(""),
    skin: demoSkin("cam"),
    header: headerModelOf({ item: SERIES, streams: resumed, t, locale: i18n.language }),
    backdropUri: demoImage("cam"),
    actions: { play: playLabelOf(SERIES, { type: "continue", episode: resumed, positionTicks: 1 }, t), watchlist: false, favorite: false, watched: false, rating: { score: null } },
    episodes: model,
    credits: creditsOf(SERIES, t),
    similar: cardsOf(["bbb", "sprite", "coffee", "spring", "sintel", "cosmos"]),
    complete: true,
  };
}

function episode(): DetailViewProps {
  const item = demoItem("cam3");
  return {
    nav: demoNav(""),
    skin: demoSkin("cam"),
    header: headerModelOf({ item, series: SERIES, t, locale: i18n.language }),
    backdropUri: demoImage("cam3"),
    actions: { play: playLabelOf(item, undefined, t), watchlist: false, favorite: false, watched: false, rating: { score: null } },
    episodes: { title: "Saison 1", seasons: [], selectedSeasonId: "s1", episodes, anchorIndex: 0 },
    complete: true,
  };
}

/** « Films ouverts Blender · 8 films, 2 vus », puis « Trier Année ». */
function Collection() {
  const { t: tr } = useTranslation();
  const wall = useMemo(() => wallOf(DEMO, tr, OPEN_FILMS.map(demoItem), { spectrum: false }), [tr]);
  const count = `${tr("media:sagaFilms", { count: 8 })}, ${tr("media:sagaWatched", { count: 2 })}`;
  return <GenreView nav={demoNav("")} here={{ label: "Films ouverts Blender", count }} sort={{ label: tr("library:sort"), value: tr("tvDetail:sortYear") }} palette={demoPalette("cosmos")} wall={wall} />;
}

function Person() {
  const ids = oldestFirst(DEMO_HERE.filter((title) => title.cary).map((title) => ({ id: title.id, ProductionYear: title.year }))).map((title) => title.id);
  const cards = cardsOf(ids, (card, id) => ({ ...card, focusNote: t("tvDetail:inTheRole", { role: demoTitle(id).cary }) }));
  return (
    <PersonView
      nav={demoNav("")}
      name="Cary Grant"
      summary={t("tvDetail:personTitles", { role: t("media:roleActor"), count: ids.length })}
      rowTitle={t("tvDetail:oldestFirst")}
      cards={cards}
      skin={demoSkin(ids[0])}
      onLongPressCard={HOLD}
    />
  );
}

/** Trois demandes (`DM`) : deux arrivent, une attend. */
const WAITED: ReadonlyArray<readonly [string, MyTitle["state"], number | null, number | null]> = [
  ["sunset", "arriving", 72, 12 * 60],
  ["third", "arriving", 34, 40 * 60],
  ["rashomon", "pending", null, null],
];
const REQUESTS: MyTitle[] = WAITED.map(([id, state, percent, etaSeconds], n) => ({
  key: `movie:${n + 1}`,
  mediaType: "movie",
  tmdbId: n + 1,
  title: demoTitle(id).title,
  year: demoTitle(id).year,
  imageUrl: demoPoster(id),
  seasons: null,
  state,
  percent,
  etaSeconds,
}));

const Requests = () => (
  <RequestsView
    nav={demoNav("Requests")}
    title={t("requests:dockLabel")}
    note={t("requests:panelNote")}
    items={REQUESTS.map((title) => requestItemModel(title, t, STILL_READING))}
    loadingText={t("requests:loading")}
    empty={{ message: t("requests:empty"), actionLabel: t("common:browseLibraries") }}
  />
);

/** Le volet de l'artefact : les saisons 2 et 3 cochées, la première déjà là. */
const seasonsSheet = (): SeasonsSheetModel => {
  const count = (n: number) => t("requests:seasonEpisodes", { count: n });
  return {
    title: "Caminandes",
    subtitle: t("requests:seasonsSubtitle"),
    all: { label: t("requests:seasonsAll"), selected: false },
    seasons: [
      { number: 1, label: "Saison 1", detail: undefined, selected: false, status: { label: t("requests:seasonInLibrary"), tone: "ready" } },
      { number: 2, label: "Saison 2", detail: count(3), selected: true },
      { number: 3, label: "Saison 3", detail: count(4), selected: true },
      { number: 0, label: "Spéciaux", detail: count(2), selected: false },
    ] as SeasonsSheetModel["seasons"],
    submit: { label: t("requests:seasonsSubmit", { count: 2 }), kind: "request" },
  };
};

const FILM_KEYS = ["detail:primary", "detail:trailer", "detail:list", "saga:0", "similar:0"];

export const FICHES: BenchScene[] = [
  lettre("demandes", "Mes demandes", { focus: [requestRowKey("movie:1"), requestRowKey("movie:3")], titles: ["sunset", "third", "rashomon"], render: () => <Requests /> }),
  lettre("fiche-film", "Un film", { focus: FILM_KEYS, titles: ["tos"], render: () => <WithZone><DetailView {...film("tos")} /></WithZone> }),
  lettre("fiche-film-suite", "Un film, la suite", { focus: "extra:0", titles: ["tos", ...OPEN_FILMS], images: ["tos1", "tos2", "tos3"].map(demoImage), render: () => <WithZone><DetailView {...film("tos")} /></WithZone> }),
  lettre("fiche-sans-image", "Un film sans image de fond", { focus: ["detail:primary", "similar:0"], titles: ["forbidden"], render: () => <WithZone><DetailView {...film("forbidden")} /></WithZone> }),
  lettre("fiche-serie", "Une série", { focus: ["detail:primary", "season:0", "season:1", "similar:0"], titles: ["cam"], render: () => <WithZone><DetailView {...series()} /></WithZone> }),
  lettre("fiche-serie-episodes", "Une série, ses épisodes", { focus: "episode:2", titles: ["cam", "bbb", "sprite", "coffee", "spring", "sintel", "cosmos"], images: ["cam1", "cam2", "cam3"].map(demoImage), render: () => <WithZone><DetailView {...series()} /></WithZone> }),
  lettre("fiche-episode", "Un épisode", { focus: ["detail:primary", "detail:series", "episode:0"], titles: ["cam"], images: ["cam1", "cam2", "cam3"].map(demoImage), render: () => <WithZone><DetailView {...episode()} /></WithZone> }),
  lettre("collection", "Une collection", { focus: ["grid:0", "pill:here", "pill:sort"], titles: OPEN_FILMS, render: () => <Collection /> }),
  lettre("personne", "Une personne", { focus: ["person:0", "person:2"], titles: ["friday", "nbnw", "charade"], render: () => <WithZone><Person /></WithZone> }),
  lettre("saisons", "Demander des saisons", { focus: ["sheet:season:2", "sheet:season:all"], titles: ["cam"], render: () => <><DetailView {...series()} /><SeasonsSheet sheet={seasonsSheet()} skin={demoSkin("cam")} /></> }),
];
