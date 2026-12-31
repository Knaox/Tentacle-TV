import { memo, useCallback, useEffect, useMemo, useRef, type ReactElement, type ReactNode } from "react";
import { StyleSheet, View, type NativeScrollEvent, type NativeSyntheticEvent } from "react-native";
import { FlashList, type ListRenderItemInfo } from "@shopify/flash-list";
import { GRID_END_REACHED_SCREENS, GRID_KEY_PREFIX, gridIndexOf, revealOffset } from "@tentacle-tv/tv-core";
import { useCardMetrics } from "../../cards/cardSizeMode";
import { useForcedFocusKey } from "../../focus/focusPreview";
import { FocusGroup } from "../../focus/FocusGroup";
import { NATIVE_RING } from "../../focus/nativeRing";
import { Rise, RiseGroup } from "../../motion/rise";
import { mountProfile } from "../../render/mountProfile";
import { GRID_GAP, lineHeight, lineStride, posterWidth } from "./gridGeometry";
import { useGridLines, type GridLineOf } from "./gridLines";
import { createGridMotion } from "./gridMotion";
import { useGridSettleSignals } from "./gridSettlePort";
import { GridSkeleton } from "./GridSkeleton";
import { settledTold } from "./settledTold";
import { Spectrum } from "./Spectrum";
import { useGridAhead } from "./useGridAhead";
import { WALL, WALL_LINE_REVEAL, wallViewport } from "./wallLayout";
import { WallLine, type WallCard } from "./WallLine";
import { WallTell } from "./WallTell";
import type { WallToldSource } from "./wallTold";

export type { WallCard } from "./WallLine";

/**
 * LE MUR (artefact « Mue TV », `wall`) : des affiches 2:3 à perte de vue — une
 * bibliothèque rangée par couleur, un genre, une saga. La tête ne bouge
 * jamais : les pastilles de la page (`tools`), ce que l'on vise écrit en grand
 * (`WallTell`), et le spectre d'un arc-en-ciel (`spectrum`). Le mur glisse
 * dessous, dans sa fenêtre ; les affiches ne changent ni de taille ni de place.
 *
 * Les lignes sont RECYCLÉES (FlashList) : mille titres coûtent les trois lignes
 * qu'on voit. Un pas du focus ne redessine que l'affiche quittée, l'affiche
 * visée, la tête et une barre du spectre (`wallTold`, hors du rendu).
 *
 * Clés de focus : `${focusPrefix}:${index}` ; chaque ligne est une section
 * (`${focusPrefix}:line:<n>`) : HAUT et BAS vont à la ligne voisine, au plus
 * proche. `library:empty`, le groupe de ce qui remplace le mur (`empty`).
 */
export interface PosterWallProps {
  tools: ReactNode;
  told: WallToldSource;
  cards: readonly WallCard[];
  /** Le spectre : la couleur de chaque barre (tv-core `spectrumBars`). Absent : le mur commence plus haut. */
  spectrum?: readonly string[] | null;
  /** Colonnes ; absentes : celles de la taille des cartes réglée. */
  columns?: number;
  loading?: boolean;
  /** À la place du mur : aucun titre. */
  empty?: ReactElement | null;
  focusPrefix?: string;
  onPressCard?: (card: WallCard) => void;
  onLongPressCard?: (card: WallCard) => void;
  onFocusCard?: (card: WallCard, index: number) => void;
  /** Le mur vient de se poser sur cette affiche : ce qui l'entoure peut se préparer. */
  onSettled?: (index: number) => void;
  onEndReached?: () => void;
}

export const PosterWall = memo(function PosterWall({ tools, told: source, cards, spectrum = null, loading = false, empty = null, ...wall }: PosterWallProps) {
  const rainbow = spectrum !== null;
  // Android TV : la tête attend que le focus se pose, elle n'écrit pas chaque titre dépassé.
  const told = useMemo(() => (NATIVE_RING ? settledTold(source) : source), [source]);
  return (
    <View style={StyleSheet.absoluteFill} pointerEvents="box-none">
      <RiseGroup>
        <Rise index={0} style={[styles.head, styles.tools]}>{tools}</Rise>
        {empty ? null : <Rise index={1} style={[styles.head, styles.tell]}><WallTell source={told} /></Rise>}
        {spectrum && !loading && !empty ? (
          <Rise index={2} style={[styles.head, styles.spectrum]}><Spectrum colors={spectrum} count={cards.length} source={told} /></Rise>
        ) : null}
      </RiseGroup>
      <View style={[styles.window, { top: rainbow ? WALL.topBelowSpectrum : WALL.top }]}>
        {loading ? (
          <View style={styles.still}><GridSkeleton columns={wall.columns} rows={2} /></View>
        ) : empty ? (
          <FocusGroup focusKey="library:empty" style={styles.still}>{empty}</FocusGroup>
        ) : (
          <RiseGroup delayMs={LINES_DELAY_MS}>
            <Lines cards={cards} rainbow={rainbow} {...wall} />
          </RiseGroup>
        )}
      </View>
    </View>
  );
});

/** Les lignes montent après les trois morceaux de la tête (60, puis 42 de l'un à l'autre). */
const LINES_DELAY_MS = 60 + 3 * 42;

type LinesProps = Omit<PosterWallProps, "tools" | "told" | "spectrum" | "loading" | "empty"> & { rainbow: boolean };
type Line = GridLineOf<WallCard>;

function Lines({ cards, rainbow, columns: forced, focusPrefix = GRID_KEY_PREFIX, onPressCard, onLongPressCard, onFocusCard, onSettled, onEndReached }: LinesProps) {
  const metrics = useCardMetrics();
  const columns = forced ?? metrics.gridColumns;
  const width = posterWidth(columns);
  const height = lineHeight(width);
  const stride = lineStride(width);
  const radius = metrics.poster.radius;
  const lines = useGridLines(cards, columns);
  const list = useRef<FlashList<Line>>(null);
  const motion = useMemo(() => createGridMotion(), []);
  useEffect(() => () => motion.dispose(), [motion]);
  const onScroll = useCallback((event: NativeSyntheticEvent<NativeScrollEvent>) => motion.scrolled(event.nativeEvent.contentOffset.y), [motion]);
  // La colonne rendue après un défilement accéléré, et ce qui se prépare une fois le mur posé.
  const window = useMemo(() => ({ firstLineTop: WALL.padTop, viewport: wallViewport(rainbow) }), [rainbow]);
  useGridSettleSignals(motion, stride, window);
  const visited = useRef<number | null>(null);
  useEffect(() => motion.onSettled(() => {
    const index = visited.current;
    visited.current = null;
    if (index !== null) onSettled?.(index);
  }), [motion, onSettled]);
  const ahead = useGridAhead(list, cards, columns, undefined);
  const focusCard = useCallback((card: WallCard, index: number) => {
    visited.current = index;
    motion.focused();
    ahead?.(card);
    onFocusCard?.(card, index);
  }, [motion, ahead, onFocusCard]);
  // Focus FIGÉ du banc : rien ne fait défiler le mur, on le pose là où le focus le mènerait — à la
  // liste dessinée (`onLoad`), puis à chaque clé.
  const frozenKey = useForcedFocusKey();
  const pose = useCallback(() => {
    const index = frozenKey === null ? null : gridIndexOf(frozenKey, focusPrefix);
    if (index === null) return;
    const line = Math.floor(index / columns);
    const content = WALL.padTop + lines.length * stride - GRID_GAP + WALL.padBottom;
    const offset = revealOffset(WALL_LINE_REVEAL, { top: WALL.padTop + line * stride, height }, { viewport: wallViewport(rainbow), content, insetTop: 0, insetBottom: 0 }, 0);
    list.current?.scrollToOffset({ offset, animated: false });
  }, [frozenKey, focusPrefix, columns, stride, height, lines.length, rainbow]);
  useEffect(pose, [pose]);
  const renderItem = useCallback(
    ({ item, index }: ListRenderItemInfo<Line>) => (
      <WallLine
        line={item}
        index={index}
        width={width}
        height={height}
        radius={radius}
        focusPrefix={focusPrefix}
        onPressCard={onPressCard}
        onLongPressCard={onLongPressCard}
        onFocusCard={focusCard}
      />
    ),
    [width, height, radius, focusPrefix, onPressCard, onLongPressCard, focusCard],
  );
  return (
    <FlashList
      ref={list}
      key={`wall-${columns}`}
      data={lines}
      keyExtractor={lineKey}
      renderItem={renderItem}
      estimatedItemSize={stride}
      drawDistance={mountProfile().gridDrawDistance}
      ItemSeparatorComponent={Separator}
      contentContainerStyle={styles.content}
      showsVerticalScrollIndicator={false}
      // Pas de barre d'index du défilement rapide de tvOS (cf. `PosterGrid`).
      overrideProps={SCROLL_PROPS}
      onScroll={onScroll}
      onLoad={pose}
      onEndReached={onEndReached}
      onEndReachedThreshold={GRID_END_REACHED_SCREENS}
    />
  );
}

const lineKey = (line: Line) => line.cards[0].id;
const Separator = () => <View style={styles.separator} />;
const SCROLL_PROPS = { showsScrollIndex: false };

const styles = StyleSheet.create({
  head: { position: "absolute", left: WALL.left, right: WALL.right },
  tools: { top: WALL.toolsTop },
  tell: { top: WALL.tellTop },
  spectrum: { top: WALL.spectrumTop },
  window: { position: "absolute", left: WALL.left - WALL.bleed, right: WALL.right - 2 * WALL.bleed, bottom: 0, overflow: "hidden" },
  still: { paddingTop: WALL.padTop, paddingHorizontal: WALL.bleed },
  content: { paddingTop: WALL.padTop, paddingBottom: WALL.padBottom, paddingHorizontal: WALL.bleed },
  separator: { height: GRID_GAP },
});
