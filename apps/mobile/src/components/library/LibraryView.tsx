/**
 * UNE BIBLIOTHÈQUE : sa tête, la série en cours si c'en est une de séries, son mur d'affiches, et le ruban de ses couleurs
 * sous le pouce (au bord droit d'un téléphone, sous la tête d'une tablette).
 *
 * L'onglet et une bibliothèque ouverte d'ailleurs partagent cette vue ; l'onglet y ajoute les puces qui passent de l'une à
 * l'autre.
 */
import { useCallback, useEffect, useMemo, useState } from "react";
import { RefreshControl, StyleSheet, View } from "react-native";
import { runOnJS, useAnimatedReaction, useSharedValue, type SharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import { useAim, useAimedLook, type DrawnGrid } from "@/components/catalog/useAim";
import { ColorSpine } from "@/components/catalog/ColorSpine";
import { PosterWall, rowHeight } from "@/components/catalog/PosterWall";
import { PageBack } from "@/components/catalog/PageBack";
import { holdTile, useOpenTile, useTileImages } from "@/components/catalog/tile";
import { WallScroll } from "@/components/catalog/WallScroll";
import { PageTrouble, WallWaiting } from "@/components/catalog/WallStates";
import { ActiveFilters } from "@/components/filters/ActiveFilters";
import { FilterSheet } from "@/components/filters/FilterSheet";
import { useBrowse } from "@/components/filters/useBrowse";
import { useFilterChips } from "@/components/filters/useFilterWords";
import { BeyondSections } from "@/components/search/Beyond";
import { useBeyond } from "@/components/search/useBeyond";
import {
  Button, Gutter, GutterProvider, Message, SkinProvider, useContentWidth, useGrid, useGutters, useKitSize, useSettledColor,
} from "@/kit";
import { NoPull, useScreenScroll } from "@/kit/navigation";
import { useShellInsets } from "@/kit/shell";
import { usePullToRefresh } from "@/hooks/usePullToRefresh";
import { LibraryHead, type LibraryChoice } from "./LibraryHead";
import { LibrarySearch } from "./LibrarySearch";
import { SeriesNowCard } from "./SeriesNowCard";
import { useRandom } from "./useRandom";
import { useWall, type Wall } from "./useWall";
import { useCounts } from "@/hooks/useCounts";

export interface LibraryViewProps {
  library: LibraryChoice & { kind?: string | null };
  libraries?: readonly LibraryChoice[];
  onPick?: (id: string) => void;
}

/** La place du ruban, au bord droit d'un téléphone. */
const SPINE_ROOM = 22;
/** Page défilée au-delà : on regarde le mur, rien ne s'y range plus. */
const WATCHING = 140;
const SERIES_IMAGES = { posterHeight: 450, bannerHeight: 1080, logoHeight: 240, quality: 85 };

export function LibraryView(props: LibraryViewProps) {
  const look = useAimedLook();
  return (
    <SkinProvider face={look.face}>
      <Body {...props} aimed={look.aimed} setAimed={look.setAimed} />
    </SkinProvider>
  );
}

type Aiming = Pick<ReturnType<typeof useAimedLook>, "aimed" | "setAimed">;

function Body({ library, libraries, onPick, aimed, setAimed }: LibraryViewProps & Aiming) {
  const { t, i18n } = useTranslation(["library", "common"]);
  const { counted } = useCounts();
  const { pad } = useKitSize();
  const { left, right } = useGutters();
  const width = useContentWidth();
  const insets = useShellInsets();
  const scroll = useScreenScroll();
  const top = useSharedValue(0);
  const grid = useGrid();
  const images = useTileImages(grid.cell);
  // Le ruban prend une place au mur du téléphone : ses mesures sont les siennes.
  const drawn = useSharedValue<DrawnGrid>({ columns: grid.columns, step: rowHeight(grid) });
  const [filtering, setFiltering] = useState(false);
  const [searching, setSearching] = useState(false);
  const { id, kind } = library;

  const browse = useBrowse(id);
  const { state, apply } = browse;
  const wall = useWall(id, state, images);
  useHandsOff(scroll.scrollY, wall.hold);
  const facts = useCoreQuery({ domain: "library", type: "wallFacts", libraryId: id });
  const genres = useCoreQuery({ domain: "library", type: "libraryGenres", libraryId: id });
  const languages = useCoreQuery({ domain: "library", type: "wallLanguages", libraryId: id, locale: i18n.language });
  const shelves = useMemo(() => (genres.data ?? []).map((one) => ({ id: one.Id, name: one.Name })), [genres.data]);
  const platforms = wall.platforms;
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
  const spine = wall.order?.ribbon ?? null;
  // La couleur de chaque titre par sa clé : sous la main, le mur garde un ordre que le ruban a déjà dépassé.
  const tints = useMemo(() => {
    if (!wall.order || !spine) return undefined;
    const known = new Map(spine.whole.map((color, at) => [wall.order!.keys[at], color]));
    return wall.tiles.map((tile) => known.get(tile.key));
  }, [wall.order, wall.tiles, spine]);
  const beside = spine !== null && !pad;
  const reset = useCallback(() => { apply({ kind: "setSearch", value: "" }); chips.forEach((chip) => apply(chip.remove)); setSearching(false); }, [apply, chips]);
  const { aim, follow } = useAim({ tiles: wall.tiles, grid: drawn, scroll, top, setAimed, hold: wall.hold });

  return (
    <View style={StyleSheet.absoluteFill}>
      <WallScroll scroll={scroll} refreshControl={<RefreshControl refreshing={pull.refreshing} onRefresh={pull.onRefresh} tintColor={tint} progressViewOffset={insets.top} />}>
        <GutterProvider left={left} right={beside ? right + SPINE_ROOM : right}>
        <Gutter>
          <LibraryHead
            library={library} libraries={libraries} onPick={onPick} browse={browse} facts={facts.data ?? null} time={wall.time}
            narrowed={narrowed} total={wall.status === "ready" || narrowed ? wall.total : null}
            onRandom={random.draw} drawing={random.drawing} onFilters={() => setFiltering(true)} onSearch={() => setSearching((was) => !was)}
          />
          {searching ? <LibrarySearch key={id} name={library.name} onSearch={(value) => apply({ kind: "setSearch", value })} onClose={() => { setSearching(false); apply({ kind: "setSearch", value: "" }); }} /> : null}
          <ActiveFilters chips={chips} apply={apply} />
          {now.data && !narrowed ? <View style={st.series}><SeriesNowCard now={now.data} width={width} /></View> : null}
          {spine && pad ? <NoPull style={st.lying}><ColorSpine ribbon={spine} tiles={wall.tiles} vertical={false} onAim={aim} follow={follow} /></NoPull> : null}
        </Gutter>
          <WallBody drawn={drawn} wall={wall} scrollY={scroll.scrollY} top={top} marked={aimed?.key ?? null} tints={tints} onOpen={openTile} onHold={holdTile} narrowed={narrowed} onReset={reset} />
        </GutterProvider>
        <Gutter><BeyondSections beyond={beyond} grid /></Gutter>
      </WallScroll>
      {beside && spine ? (
        <NoPull style={[st.standing, { top: insets.top + 64, bottom: insets.bottom + 14 }]}>
          <ColorSpine ribbon={spine} tiles={wall.tiles} vertical onAim={aim} follow={follow} style={st.fill} />
        </NoPull>
      ) : null}
      {libraries ? null : <PageBack title={library.name} />}
      <FilterSheet
        visible={filtering} onClose={() => setFiltering(false)} browse={browse} genres={shelves} platforms={platforms} languages={languages.data}
        status favorites count={wall.status === "loading" ? null : wall.total}
      />
      {/* Ce que VoiceOver entend quand le mur a répondu à un filtre. */}
      {narrowed && wall.status === "ready" ? <View accessibilityLiveRegion="polite" accessibilityLabel={t("common:resultCount", counted(wall.total))} /> : null}
    </View>
  );
}

interface WallBodyProps {
  drawn: SharedValue<DrawnGrid>;
  wall: Wall;
  scrollY: SharedValue<number>;
  top: SharedValue<number>;
  marked: string | null;
  tints?: readonly (string | undefined)[];
  narrowed: boolean;
  onOpen: (tile: TitleTile) => void;
  onHold?: (tile: TitleTile) => void;
  onReset: () => void;
}

/** Le mur, ou ce qui tient sa place. */
function WallBody({ drawn, wall, scrollY, top, marked, tints, narrowed, onOpen, onHold, onReset }: WallBodyProps) {
  const { t } = useTranslation(["library", "common"]);
  const { left, right } = useGutters();
  const grid = useGrid();
  useEffect(() => { drawn.value = { columns: grid.columns, step: rowHeight(grid) }; }, [drawn, grid]);
  if (wall.status === "loading") return <Gutter><WallWaiting grid={grid} /></Gutter>;
  if (wall.status === "refused") return <Gutter style={st.state}><PageTrouble onRetry={() => void wall.reload()} /></Gutter>;
  if (wall.tiles.length === 0) {
    return (
      <Gutter style={st.state}>
        <Message art={{ icon: "film_strip-regular" }} title={t(narrowed ? "library:emptyFilteredTitle" : "library:emptyTitle")} text={t(narrowed ? "library:emptyFilteredHint" : "library:emptyHint")}>
          {narrowed ? <Button onPress={onReset}>{t("common:resetFilters")}</Button> : null}
        </Message>
      </Gutter>
    );
  }
  return (
    <PosterWall
      tiles={wall.tiles} grid={grid} scrollY={scrollY} top={top} marked={marked} tints={tints} onOpen={onOpen} onHold={onHold} onEnd={wall.more}
      style={{ marginLeft: left, marginRight: right }}
    />
  );
}

/** La page est défilée : on regarde le mur, il ne se range plus sous les yeux ; revenue en haut, il se range. */
function useHandsOff(scrollY: SharedValue<number>, hold: (held: boolean) => void): void {
  useAnimatedReaction(() => scrollY.value > WATCHING, (watching, was) => {
    if (was !== null && watching !== was) runOnJS(hold)(watching);
  }, [hold]);
}

const st = StyleSheet.create({
  series: { marginBottom: 22 },
  lying: { marginBottom: 22, marginTop: 4, zIndex: 2 },
  standing: { position: "absolute", right: 6 },
  fill: { flex: 1 },
  state: { paddingTop: 28 },
});
