/**
 * UNE BIBLIOTHÈQUE : son nom, ce qu'il reste à y voir, la série en cours si c'en est une de séries, et son mur d'affiches.
 * Ce qui range et ce qui tire au hasard est sous le pouce (`WallDock`) ; le bord droit la parcourt d'un geste, par couleur,
 * par lettre, par décennie (`LibraryEdge`).
 *
 * L'onglet et une bibliothèque ouverte d'ailleurs partagent cette vue ; l'onglet écrit les noms lui-même, au-dessus d'elle.
 */
import { useCallback, useEffect, useMemo, useState } from "react";
import { RefreshControl, StyleSheet, View } from "react-native";
import { runOnJS, useAnimatedReaction, useSharedValue, type SharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { AIMED_PLACE, useAim, useAimedLook, type DrawnGrid } from "@/components/catalog/useAim";
import { ColorSpine } from "@/components/catalog/ColorSpine";
import { rowHeight } from "@/components/catalog/PosterWall";
import { PageBack } from "@/components/catalog/PageBack";
import { holdTile, useOpenTile, useTileImages } from "@/components/catalog/tile";
import { PAD_HEAD, WallScroll } from "@/components/catalog/WallScroll";
import { FilterSheet } from "@/components/filters/FilterSheet";
import { SheetSearch } from "@/components/filters/SheetSearch";
import { useBrowse, type BrowseMemory } from "@/components/filters/useBrowse";
import { useFilterChips } from "@/components/filters/useFilterWords";
import { BeyondSections } from "@/components/search/Beyond";
import { useBeyond } from "@/components/search/useBeyond";
import { GiantTitle, Gutter, SkinProvider, useContentWidth, useGrid, useKitSize, useSettledColor } from "@/kit";
import { NoPull, useScreenScroll } from "@/kit/navigation";
import { useShellInsets } from "@/kit/shell";
import { useHeaderFace } from "@/kit/shell/shellStore";
import { useCounts } from "@/hooks/useCounts";
import { usePullToRefresh } from "@/hooks/usePullToRefresh";
import { LibraryEdge } from "./LibraryEdge";
import { keepPlace, placeOf } from "./libraryMemory";
import { LoneName, NAMES_HEIGHT, type LibraryChoice } from "./LibraryNames";
import { QUICK_HEIGHT, QuickFilters } from "./QuickFilters";
import { SeriesNowCard } from "./SeriesNowCard";
import { usePlace } from "./usePlace";
import { useRandom } from "./useRandom";
import { useWall } from "./useWall";
import { WallBody } from "./WallBody";
import { DOCK_FOOT, WallDock } from "./WallDock";

export interface LibraryViewProps {
  library: LibraryChoice;
  /** L'onglet écrit les noms au-dessus de la page, et les fait suivre : elle leur laisse la place. */
  headY?: SharedValue<number>;
  /** De combien l'onglet a glissé cette page de côté. */
  slide?: SharedValue<number>;
  /** Rouvrir où l'on était : une page qu'on quitte et retrouve, pas celle qu'on empile. */
  remember?: boolean;
}

/** Page défilée au-delà : on regarde le mur, rien ne s'y range plus. */
const WATCHING = 140;
/** Entre le nom, les filtres et le mur. */
const AIR = { name: 8, chips: 16 } as const;
/** Du haut de la page au mur, quand rien d'autre n'y est. */
export const LIBRARY_HEAD = NAMES_HEIGHT + AIR.name + QUICK_HEIGHT + AIR.chips;
const SERIES_IMAGES = { posterHeight: 450, bannerHeight: 1080, logoHeight: 240, quality: 85 };
/** Jellyfin cherche : on attend la fin d'une rafale de frappe. */
const SEARCH_WAIT = 300;

export function LibraryView(props: LibraryViewProps) {
  const look = useAimedLook();
  // Le voile du haut se fond dans CETTE page : sans rien dire, il gardait la couleur de l'accueil.
  useHeaderFace(props.headY ? "libraries" : "library", look.face);
  return (
    <SkinProvider face={look.face}>
      <Body {...props} aimed={look.aimed} setAimed={look.setAimed} />
    </SkinProvider>
  );
}

type Aiming = Pick<ReturnType<typeof useAimedLook>, "aimed" | "setAimed">;

function Body({ library, headY, slide, remember = false, aimed, setAimed }: LibraryViewProps & Aiming) {
  const { t, i18n } = useTranslation(["library", "common", "mue"]);
  const { counted } = useCounts();
  const { pad, height } = useKitSize();
  const width = useContentWidth();
  const insets = useShellInsets();
  const scroll = useScreenScroll();
  const { scrollY } = scroll;
  const top = useSharedValue(0);
  const grid = useGrid();
  const images = useTileImages(grid.cell);
  const drawn = useSharedValue<DrawnGrid>({ columns: grid.columns, step: rowHeight(grid) });
  useEffect(() => { drawn.value = { columns: grid.columns, step: rowHeight(grid) }; }, [drawn, grid]);
  const [filtering, setFiltering] = useState(false);
  const { id, name, kind } = library;

  const memory = useMemo<BrowseMemory | undefined>(() => (
    remember ? { read: () => placeOf(id).browse, write: (browse) => keepPlace(id, { browse }) } : undefined
  ), [id, remember]);
  const browse = useBrowse(id, memory);
  const { state, sorts, apply } = browse;
  const wall = useWall(id, state, images);
  useHandsOff(scrollY, wall.hold);
  usePlace({ id, remember, scroll, top, sky: insets.top, titles: wall.tiles.length, asked: state ? JSON.stringify(state) : null });
  useAnimatedReaction(() => scrollY.value, (y) => { if (headY) headY.value = y; }, [headY]);

  const facts = useCoreQuery({ domain: "library", type: "wallFacts", libraryId: id });
  const genres = useCoreQuery({ domain: "library", type: "libraryGenres", libraryId: id });
  const languages = useCoreQuery({ domain: "library", type: "wallLanguages", libraryId: id, locale: i18n.language });
  const shelves = useMemo(() => (genres.data ?? []).map((one) => ({ id: one.Id, name: one.Name })), [genres.data]);
  const { platforms } = wall;
  const chips = useFilterChips(state, shelves, platforms, languages.data);
  const narrowed = chips.length > 0 || (state?.search ?? "") !== "";
  const ofSeries = kind === "tvshows";
  const now = useCoreQuery(ofSeries ? { domain: "library", type: "wallSeriesNow", libraryId: id, imageSizes: SERIES_IMAGES } : null);
  const random = useRandom(id, state);

  const openTile = useOpenTile();
  const twins = useMemo(() => wall.tiles.slice(0, 60).map(({ title, year }) => ({ name: title, year })), [wall.tiles]);
  const beyond = useBeyond({ query: state?.search ?? "", kind: ofSeries ? "series" : kind === "movies" ? "movie" : undefined, library: twins, ready: wall.status === "ready" || wall.total === 0 });

  const pull = usePullToRefresh(() => Promise.all([wall.reload(), facts.reload(), now.reload()]));
  const tint = useSettledColor("ink3");
  const ribbon = wall.order?.ribbon ?? null;
  // La couleur de chaque titre par sa clé : sous la main, le mur garde un ordre que le ruban a déjà dépassé.
  const tints = useMemo(() => {
    if (!wall.order || !ribbon) return undefined;
    const known = new Map(ribbon.whole.map((color, at) => [wall.order!.keys[at], color]));
    return wall.tiles.map((tile) => known.get(tile.key));
  }, [wall.order, wall.tiles, ribbon]);
  const reset = useCallback(() => { apply({ kind: "setSearch", value: "" }, ...chips.map((chip) => chip.remove)); }, [apply, chips]);
  // Une couleur se regarde au tiers de l'écran ; une lettre commence en haut.
  const lead = ribbon ? height * AIMED_PLACE : insets.top + 8;
  const { aim, follow } = useAim({ tiles: wall.tiles, grid: drawn, scroll, top, lead, setAimed, hold: wall.hold });

  // Rien dans cette bibliothèque : la page le dit, il n'y a ni nombre à lire ni ordre à choisir.
  const bare = !narrowed && facts.data?.total === 0;
  // Un titre : rien à ranger, rien à tirer au hasard.
  const lone = bare || (!narrowed && facts.data?.total === 1);
  const sort = sorts.find((one) => one.by === state?.sortBy);
  const sorted = sort ? t(sort.label as "mue:library.sortColor") : "";
  const total = wall.status === "loading" ? null : wall.total;
  const count = total === null ? " " : t(narrowed ? "common:resultCount" : "library:titles", counted(total));
  const about = facts.data ? [t("library:titles", counted(facts.data.total)), wall.time ? t("mue:library.whole", { time: wall.time }) : null].filter(Boolean).join(", ") : undefined;

  return (
    <View style={StyleSheet.absoluteFill}>
      <WallScroll scroll={scroll} foot={lone ? 0 : DOCK_FOOT - 30} refreshControl={<RefreshControl refreshing={pull.refreshing} onRefresh={pull.onRefresh} tintColor={tint} progressViewOffset={insets.top} />}>
        <Gutter>
          {headY ? <View style={st.names} /> : pad ? <GiantTitle size="page" max={58} style={st.title}>{name}</GiantTitle> : <LoneName library={library} />}
          {bare ? null : <View style={st.quick}><QuickFilters browse={browse} facts={facts.data ?? null} chips={chips} onReset={reset} /></View>}
          {now.data && !narrowed ? <View style={st.series}><SeriesNowCard now={now.data} width={width} /></View> : null}
          {ribbon && pad ? <NoPull style={st.lying}><ColorSpine ribbon={ribbon} tiles={wall.tiles} vertical={false} onAim={aim} follow={follow} /></NoPull> : null}
        </Gutter>
        <WallBody wall={wall} grid={grid} scrollY={scrollY} top={top} marked={aimed?.key ?? null} tints={tints} onOpen={openTile} onHold={holdTile} narrowed={narrowed} onReset={reset} />
        <Gutter><BeyondSections beyond={beyond} grid /></Gutter>
      </WallScroll>
      <LibraryEdge wall={wall} scrollY={scrollY} top={top} grid={drawn} head={(pad ? PAD_HEAD : 0) + LIBRARY_HEAD} onAim={aim} follow={follow} />
      {headY ? null : <PageBack title={name} />}
      {lone || !sort ? null : (
        <WallDock
          sort={sorted} count={count} narrowed={narrowed} label={`${t("common:sortAndFilter")}. ${t("library:sortedBy", { sort: sorted })}. ${count}`}
          icon={sort.by === "Color" ? "palette-fill" : state?.sortOrder === "Descending" ? "sort_descending-regular" : "sort_ascending-regular"}
          onOpen={() => setFiltering(true)} random={t("mue:library.random")} drawing={random.drawing} onRandom={random.draw} slide={slide}
        />
      )}
      <FilterSheet
        visible={filtering} onClose={() => setFiltering(false)} browse={browse} genres={shelves} platforms={platforms} languages={languages.data}
        status favorites count={total} about={about} search={<SheetSearch browse={browse} name={name} wait={SEARCH_WAIT} onSubmit={() => setFiltering(false)} />}
      />
      {/* Ce que VoiceOver entend quand le mur a répondu à un filtre. */}
      {narrowed && wall.status === "ready" ? <View accessibilityLiveRegion="polite" accessibilityLabel={t("common:resultCount", counted(wall.total))} /> : null}
    </View>
  );
}

/** La page est défilée : on regarde le mur, il ne se range plus sous les yeux ; revenue en haut, il se range. */
function useHandsOff(scrollY: SharedValue<number>, hold: (held: boolean) => void): void {
  useAnimatedReaction(() => scrollY.value > WATCHING, (watching, was) => {
    if (was !== null && watching !== was) runOnJS(hold)(watching);
  }, [hold]);
}

const st = StyleSheet.create({
  names: { height: NAMES_HEIGHT },
  title: { minHeight: NAMES_HEIGHT, justifyContent: "flex-end" },
  quick: { marginTop: AIR.name, marginBottom: AIR.chips },
  series: { marginBottom: 22 },
  lying: { marginBottom: 22, marginTop: 4, zIndex: 2 },
});
