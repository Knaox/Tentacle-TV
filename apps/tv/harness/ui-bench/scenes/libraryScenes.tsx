import { useCallback, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import type { MediaItem } from "@tentacle-tv/shared";
import { isManyChoice, moviesMinutes, rainbowOrder, toneOf, tvDuration } from "@tentacle-tv/tv-core";
import { DEFAULT_FILTERS, type LibraryFilterState } from "../../../src/hooks/libraryCatalogParams";
import { sampleBlurHash } from "../../../src/redesign/color/artworkPalette";
import type { FilterSheetStack, LibraryFilterKey } from "../../../src/redesign/screens/library/libraryTypes";
import { LibraryView } from "../../../src/redesign/screens/library/LibraryView";
import type { StatusPanelProps } from "../../../src/redesign/screens/shared/StatusPanel";
import { activeFilterLabels, filterMenuOf, pillsOf } from "../../../src/redesignWiring/library/libraryFilterModel";
import { applyOption, choiceOf, clearFilters, toggleCriterion } from "../../../src/redesignWiring/library/libraryFilterSheets";
import { posterHashOf } from "../../../src/redesignWiring/library/useColorOrder";
import type { BenchData } from "../data/benchData";
import { DEMO, DEMO_HERE, demoItem } from "../data/demo/demoData";
import { filterCatalog, genresOf, libraryOf, type LibraryKind } from "../data/libraryModels";
import { navOf } from "../data/screenModels";
import { wallOf } from "../data/wallModels";
import { GroupedRows } from "./groupedRows";
import type { BenchScene } from "./types";

/**
 * La bibliothèque, sur les vrais catalogues du compte (Films, Séries, Animés :
 * les 48 premiers titres A→Z) et leurs vrais genres. Les filtres s'appliquent
 * à ce catalogue avec les règles de l'app ; la scène se manipule à la
 * télécommande (pastilles, volets, « Tout effacer »). Les pages de l'artefact,
 * elles, sont dans `lettre/bibliotheques`.
 */
type Genres = Array<{ id: string; name: string }>;

interface Setup {
  kind: LibraryKind;
  /** L'état de départ des filtres, tiré des vrais genres au besoin. */
  filters?: (genres: Genres) => Partial<LibraryFilterState>;
  menu?: boolean;
  choice?: LibraryFilterKey;
  variant?: "loading" | "empty" | "error";
  /** À la place du catalogue : autant de titres de l'artefact, répétés. */
  copies?: number;
}

const genreIds = (genres: Genres, names: string[]) => names.map((name) => genres.find((g) => g.name === name)?.id).filter((id): id is string => !!id);

/** Une bibliothèque de `count` titres : ceux de l'artefact, répétés sous d'autres identifiants. */
function copiesOf(count: number): MediaItem[] {
  return Array.from({ length: count }, (_, i) => {
    const title = DEMO_HERE[i % DEMO_HERE.length];
    return { ...demoItem(title.id), Id: `${title.id}~${i}` };
  });
}

export function LibraryScene({ data, setup }: { data: BenchData; setup: Setup }) {
  const { t } = useTranslation();
  const lib = libraryOf(data, setup.kind);
  const genres = genresOf(data, lib?.id);
  const [filters, setFilters] = useState<LibraryFilterState>(() => ({ ...DEFAULT_FILTERS, ...setup.filters?.(genres) }));
  const [open, setOpen] = useState<{ menu: boolean; choice: LibraryFilterKey | null }>({ menu: setup.menu ?? false, choice: setup.choice ?? null });
  const empty = setup.variant === "empty";
  const loading = setup.variant === "loading";
  const items = useMemo(() => {
    if (setup.copies) return copiesOf(setup.copies);
    return empty ? [] : filterCatalog(data, lib?.id, filters);
  }, [data, lib?.id, filters, empty, setup.copies]);
  const group = filters.groupBy ?? "genre";
  const rainbow = useMemo(() => (group === "color" ? rainbowOrder(items.map((item) => toneOf(sampleBlurHash(posterHashOf(item))))).map((at) => items[at]) : []), [items, group]);
  const wall = useMemo(
    () => (group === "color" ? wallOf(data, t, rainbow, { spectrum: true, image: setup.copies ? (item) => DEMO.image(item.Id.split("~")[0], "Primary") : undefined }) : null),
    [data, t, rainbow, group, setup.copies],
  );

  const onPressPill = useCallback((key: LibraryFilterKey) => setOpen(key === "filters" ? { menu: true, choice: null } : { menu: false, choice: key }), []);
  const close = useCallback(() => setOpen((o) => ({ menu: o.menu && o.choice !== null, choice: null })), []);
  const menu = open.menu ? filterMenuOf(t, filters, { library: lib?.name ?? "", count: items.length, genres }) : null;
  const choice = open.choice ? choiceOf(t, open.choice, filters, { genres, group, decades: null }) : null;
  const sheet: FilterSheetStack | null = menu || choice ? { menu, choice } : null;
  const filtered = activeFilterLabels(t, filters, genres).length > 0;
  let status: StatusPanelProps | null = null;
  if (setup.variant === "error") {
    status = {
      kind: "error",
      title: t("common:contentErrorTitle"),
      message: t("common:contentErrorMessage"),
      primary: { label: t("common:retry"), icon: "refresh" },
      secondary: { label: t("common:backHome"), icon: "home" },
    };
  } else if (empty) {
    status = { kind: "empty", title: t("library:emptyTitle"), message: t("library:emptyHint"), primary: { label: t("common:backHome"), icon: "home" } };
  }
  const minutes = moviesMinutes(items.map((item) => ({ movie: item.Type === "Movie", minutes: (item.RunTimeTicks ?? 0) / 600_000_000 })));
  const titles = t("library:titles", { count: items.length });

  return (
    <LibraryView
      nav={navOf(data, lib ? `Library_${lib.id}` : "Home")}
      title={lib?.name ?? t("common:movie")}
      facts={loading ? [t("library:loading")] : minutes && !filtered ? [titles, t("mue:library.whole", { time: tvDuration(minutes) })] : [titles]}
      pills={pillsOf(t, filters, genres, group)}
      rows={<GroupedRows data={setup.copies ? DEMO : data} items={items} mode={group === "color" ? "genre" : group} image={setup.copies ? (item) => DEMO.image(item.Id.split("~")[0], "Primary") : undefined} />}
      wall={wall}
      loading={loading}
      noResults={filtered && items.length === 0 ? { title: t("library:emptyFilteredTitle"), message: t("library:emptyFilteredHint"), actionLabel: t("library:clearAll") } : null}
      status={status}
      sheet={sheet}
      onPressPill={onPressPill}
      onClearAll={() => setFilters(clearFilters)}
      onSheetClose={close}
      onSheetApply={() => setOpen({ menu: false, choice: null })}
      onSheetClear={() => setFilters(clearFilters)}
      onSheetRow={(criterion) => {
        if (toggleCriterion(filters, criterion)) setFilters((f) => toggleCriterion(f, criterion) ?? f);
        else setOpen({ menu: true, choice: criterion });
      }}
      onSheetOption={(filter, id) => {
        setFilters((f) => applyOption(f, filter, id));
        if (!isManyChoice(filter) || id === "all") close();
      }}
    />
  );
}

/** Les affiches à précharger : la première page. */
function posters(kind: LibraryKind, count = 18) {
  return (data: BenchData) => {
    const lib = libraryOf(data, kind);
    return data
      .items(lib ? data.snapshot.catalog?.[lib.id] : undefined, count)
      .map((item) => data.image(item.Id, "Primary"))
      .filter((uri): uri is string => !!uri);
  };
}

const G = "Bibliothèque";
const scene = (id: string, label: string, setup: Setup, focusKeys: string[], settleMs = 1300): BenchScene => ({
  id: `bibliotheque/${id}`,
  group: G,
  label,
  focusKeys,
  settleMs,
  images: posters(setup.kind),
  render: (data) => <LibraryScene data={data} setup={setup} />,
});

const ACTIVE = (genres: Genres): Partial<LibraryFilterState> => ({ genreIds: genreIds(genres, ["Science-Fiction", "Action", "Thriller"]), sortBy: "CommunityRating", sortOrder: "Descending" });

export const LIBRARY_SCENES: BenchScene[] = [
  scene("films", "Films", { kind: "movies" }, ["pill:group", "group:0:0", "group:1:2"]),
  scene("series", "Séries", { kind: "series" }, ["pill:sort", "group:0:0"]),
  scene("animes", "Animés", { kind: "anime" }, ["pill:filters", "group:0:0"]),
  scene("couleur", "Rangée par couleur (vraies affiches)", { kind: "movies", filters: () => ({ groupBy: "color" }) }, ["grid:0", "grid:20", "pill:group"]),
  scene("couleur-1200", "Rangée par couleur, 1 200 titres", { kind: "movies", filters: () => ({ groupBy: "color" }), copies: 1200 }, ["grid:0", "grid:17"]),
  scene("films-1200", "1 200 titres, en rangées", { kind: "movies", copies: 1200 }, ["group:0:0", "group:1:3"]),
  scene("un-titre", "Un seul titre", { kind: "movies", copies: 1 }, ["group:0:0"]),
  scene("un-titre-couleur", "Un seul titre, par couleur", { kind: "movies", filters: () => ({ groupBy: "color" }), copies: 1 }, ["grid:0"]),
  scene("filtres-actifs", "La page porte trois genres et un tri", { kind: "movies", filters: ACTIVE }, ["pill:filters", "group:0:0"]),
  scene("filtrer", "Le volet « Filtrer », trois genres posés", { kind: "movies", filters: (g) => ({ ...ACTIVE(g), isFavorite: true, ratingMin: 7 }), menu: true }, ["sheet:row:genres", "sheet:clear"]),
  scene("genres", "Les genres, par-dessus « Filtrer »", { kind: "movies", filters: ACTIVE, menu: true, choice: "genres" }, ["sheet:option:0", "sheet:option:14"]),
  scene("genres-animes", "Les genres (Animés, 104 genres)", { kind: "anime", choice: "genres" }, ["sheet:option:1"]),
  scene("tri", "Trier, à l'envers", { kind: "movies", filters: () => ({ sortBy: "ProductionYear", sortOrder: "Ascending" }), choice: "sort" }, ["sheet:option:2"]),
  scene("plateformes", "Les plateformes", { kind: "series", filters: () => ({ platformIds: [8, 1899] }), menu: true, choice: "platforms" }, ["sheet:option:0", "sheet:option:7"]),
  scene("aucun-resultat", "Aucun résultat (Favoris + Horreur)", { kind: "movies", filters: (g) => ({ isFavorite: true, genreIds: genreIds(g, ["Horreur"]) }) }, ["empty:primary"]),
  scene("vide", "Bibliothèque vide (exemple)", { kind: "movies", variant: "empty" }, ["status:primary"]),
  scene("chargement", "Chargement", { kind: "movies", variant: "loading" }, ["pill:group"]),
  scene("chargement-couleur", "Chargement, par couleur", { kind: "movies", filters: () => ({ groupBy: "color" }), variant: "loading" }, ["pill:group"]),
  scene("erreur", "Erreur", { kind: "movies", variant: "error" }, ["status:primary", "status:secondary"]),
];
