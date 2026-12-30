import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { MediaItem } from "@tentacle-tv/shared";
import { moviesMinutes, tvDuration } from "@tentacle-tv/tv-core";
import { DEFAULT_FILTERS } from "../../../../src/hooks/libraryCatalogParams";
import { useOpenCardMetrics } from "../../../../src/redesign/openRow/OpenCardPage";
import { OpenRowSection } from "../../../../src/redesign/openRow/OpenRowSection";
import { CollectionView, type CollectionViewProps } from "../../../../src/redesign/screens/collection/CollectionView";
import { GenreView } from "../../../../src/redesign/screens/library/GenreView";
import { LibraryView } from "../../../../src/redesign/screens/library/LibraryView";
import { FIRST_ROW_REVEAL } from "../../../../src/redesignWiring/groups/firstRow";
import { filterMenuOf, pillsOf } from "../../../../src/redesignWiring/library/libraryFilterModel";
import { choiceOf } from "../../../../src/redesignWiring/library/libraryFilterSheets";
import type { LibraryFilterKey } from "../../../../src/redesign/screens/library/libraryTypes";
import { DEMO, DEMO_LISTS, DEMO_TITLES, demoItem, demoPalette, demoTitle } from "../../data/demo/demoData";
import { demoNav } from "../../data/demo/demoNav";
import { cardOf } from "../../data/models";
import { wallOf } from "../../data/wallModels";
import type { BenchScene } from "../types";
import { lettre } from "./lettreScene";

/** Les pages 20 à 24, 27, 65 : la bibliothèque, son mur, ses filtres, les listes, un genre. */

const FILMS = DEMO.list("movies");
const minutesOf = (items: readonly MediaItem[]) => moviesMinutes(items.map((item) => ({ movie: item.Type === "Movie", minutes: demoTitle(item.Id).minutes }))) ?? 0;

/** Les rangées d'une bibliothèque de l'artefact (`genres`) : le premier et le deuxième genre de chaque titre, les plus fournies d'abord. */
function genreRows(items: readonly MediaItem[]): { title: string; ids: string[] }[] {
  const rows = new Map<string, string[]>();
  for (const item of items) for (const genre of (item.Genres ?? []).slice(0, 2)) rows.set(genre, [...(rows.get(genre) ?? []), item.Id]);
  return [...rows].sort((a, b) => b[1].length - a[1].length).map(([title, ids]) => ({ title, ids }));
}

/** Des rangées d'affiches (`posters(…)`) ; `counted` : le nombre de titres à côté du nom. */
function Rows({ rows, counted = false, stays = false }: { rows: readonly { title: string; ids: readonly string[] }[]; counted?: boolean; stays?: boolean }) {
  const metrics = useOpenCardMetrics();
  const models = useMemo(() => rows.map((row) => ({ ...row, cards: row.ids.map((id) => cardOf(DEMO, demoItem(id))) })), [rows]);
  return (
    <>
      {models.map((row, rank) => (
        <OpenRowSection
          key={row.title}
          rowKey={`group:${rank}`}
          title={row.title}
          count={counted ? row.cards.length : undefined}
          cards={row.cards}
          metrics={metrics}
          reveal={stays && rank === 0 ? FIRST_ROW_REVEAL : undefined}
          onLongPressCard={() => undefined}
        />
      ))}
    </>
  );
}

const FILM_ROWS = genreRows(FILMS);
const RAINBOW = [...FILMS].sort((a, b) => demoTitle(a.Id).spectrum - demoTitle(b.Id).spectrum);

function Library({ color = false, menu = false, choice }: { color?: boolean; menu?: boolean; choice?: LibraryFilterKey }) {
  const { t } = useTranslation();
  const group = color ? "color" : "genre";
  const wall = useMemo(() => (color ? wallOf(DEMO, t, RAINBOW, { spectrum: true }) : null), [color, t]);
  const genres = useMemo(() => FILM_ROWS.map((row) => ({ id: row.title, name: row.title })), []);
  const count = FILMS.length;
  const sheet = menu || choice
    ? {
        menu: menu ? filterMenuOf(t, DEFAULT_FILTERS, { library: "Films", count, genres }) : null,
        choice: choice ? choiceOf(t, choice, DEFAULT_FILTERS, { genres, group, decades: [2020, 2010, 2000, 1960, 1950, 1940, 1920] }) : null,
      }
    : null;
  return (
    <LibraryView
      nav={demoNav("Library_films")}
      title="Films"
      facts={[t("library:titles", { count }), t("mue:library.whole", { time: tvDuration(minutesOf(FILMS)) })]}
      pills={pillsOf(t, DEFAULT_FILTERS, genres, group)}
      rows={<Rows rows={FILM_ROWS} counted stays />}
      wall={wall}
      sheet={sheet}
      onPressPill={() => undefined}
      onSheetOption={() => undefined}
      onSheetRow={() => undefined}
    />
  );
}

const inLibrary = (ids: readonly string[], films: boolean) => ids.filter((id) => (demoTitle(id).library === "films") === films);
const WATCHLIST_ROWS = [{ title: "Films", ids: inLibrary(DEMO_LISTS.watchlist, true) }, { title: "Courts métrages", ids: inLibrary(DEMO_LISTS.watchlist, false) }];

function List(props: Partial<CollectionViewProps>) {
  return <CollectionView nav={demoNav("Watchlist")} title="Ma liste" note="" rows={null} {...props} />;
}

function Watchlist() {
  const { t } = useTranslation();
  const count = DEMO_LISTS.watchlist.length;
  const facts = `${t("library:titles", { count })}, ${tvDuration(minutesOf(DEMO_LISTS.watchlist.map(demoItem)))}`;
  return (
    <List
      note={t("library:eveningHint", { count, facts })}
      palette={demoPalette("charge")}
      tools={{ evening: t("mue:library.evening"), group: t("library:groupBy"), groupValue: t("library:group_type") }}
      rows={<Rows rows={WATCHLIST_ROWS} />}
    />
  );
}

function Favorites() {
  const { t } = useTranslation();
  return <List nav={demoNav("Favorites")} title={t("common:myFavorites")} note={t("library:titles", { count: 4 })} rows={<Rows rows={[{ title: "Films et courts métrages", ids: DEMO_LISTS.favorites }]} stays />} />;
}

const GENRE = DEMO_TITLES.filter((title) => title.requested === undefined && ["Animation", "Science-fiction"].includes(title.genres[0]));

function Genre() {
  const { t } = useTranslation();
  const wall = useMemo(() => wallOf(DEMO, t, GENRE.map((title) => demoItem(title.id)), { spectrum: false }), [t]);
  return (
    <GenreView
      nav={demoNav("Search")}
      here={{ label: "Animation et science-fiction", count: t("library:titles", { count: 16 }) }}
      sort={{ label: t("library:sort"), value: t("common:sortRatingDesc") }}
      palette={demoPalette("sprite")}
      wall={wall}
    />
  );
}

function Empty() {
  const { t } = useTranslation();
  return <List empty={{ title: t("common:emptyWatchlist"), message: t("library:emptyListTv"), explore: t("library:exploreHome"), find: t("library:findTitle") }} />;
}

const films = FILMS.map((item) => item.Id);

export const BIBLIOTHEQUES: BenchScene[] = [
  lettre("films", "Une bibliothèque", { focus: ["group:0:0", "pill:filters"], titles: films, render: () => <Library /> }),
  lettre("films-couleur", "Rangée par couleur", { focus: ["grid:0", "grid:10"], titles: films, render: () => <Library color /> }),
  lettre("films-filtres", "Les filtres", { focus: ["sheet:row:status", "sheet:apply"], titles: films, render: () => <Library menu /> }),
  lettre("films-choix-tri", "Trier", { focus: "sheet:option:0", titles: films, render: () => <Library choice="sort" /> }),
  lettre("films-choix-genres", "Les genres, par-dessus les filtres", { focus: "sheet:option:0", titles: films, render: () => <Library menu choice="genres" /> }),
  lettre("ma-liste", "Ma liste", { focus: ["pill:evening", "pill:group"], titles: DEMO_LISTS.watchlist, render: () => <Watchlist /> }),
  lettre("favoris", "Mes favoris", { focus: "group:0:0", titles: DEMO_LISTS.favorites, render: () => <Favorites /> }),
  lettre("parcourir", "Parcourir un genre", { focus: ["grid:0", "pill:sort"], titles: GENRE.map((title) => title.id), render: () => <Genre /> }),
  lettre("vide", "Une liste vide", { focus: ["empty:primary", "empty:secondary"], render: () => <Empty /> }),
];
