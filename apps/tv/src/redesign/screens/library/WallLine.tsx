import { memo, useCallback } from "react";
import { Image, StyleSheet } from "react-native";
import { gridLineKey } from "@tentacle-tv/tv-core";
import { CardFrame } from "../../cards/CardFrame";
import { CardShell } from "../../cards/CardShell";
import { MissingArt } from "../../cards/MediaCard";
import { useCardFocused } from "../../cards/useCardFocused";
import { FocusSection } from "../../focus/FocusSection";
import { NATIVE_RING } from "../../focus/nativeRing";
import { Rise } from "../../motion/rise";
import { useSkin } from "../../skin/SkinProvider";
import { GRID_GAP } from "./gridGeometry";
import type { GridLineOf } from "./gridLines";
import { WALL_LINE_REVEAL } from "./wallLayout";
import { WallSlotCell } from "./WallSlotCell";

/** Une affiche du mur, réduite à ce qu'elle montre : ni marques, ni légende. */
export interface WallCard {
  id: string;
  title: string;
  posterUri?: string;
  /** OK ouvre un mur (une collection) : son affiche ne s'envole pas. */
  opensWall?: true;
}

export interface WallLineProps {
  line: GridLineOf<WallCard>;
  index: number;
  width: number;
  height: number;
  radius: number;
  focusPrefix: string;
  onPressCard?: (card: WallCard) => void;
  onLongPressCard?: (card: WallCard) => void;
  onFocusCard?: (card: WallCard, index: number) => void;
}

/** Ce que les lignes d'un mur reçoivent, défilées par la liste (`PosterWall`) ou recyclées sous le focus (`WallSlots`). */
export interface WallLinesProps extends Pick<WallLineProps, "onPressCard" | "onLongPressCard" | "onFocusCard"> {
  cards: readonly WallCard[];
  /** Le mur commence sous un spectre. */
  rainbow: boolean;
  columns?: number;
  focusPrefix?: string;
  onSettled?: (index: number) => void;
  onEndReached?: () => void;
}

/**
 * Une LIGNE du mur : une section (`<préfixe>:line:<n>`), ses affiches à leurs
 * colonnes. Recyclée par la liste : ses cellules sont clées par leur PLACE, et
 * l'image par son adresse — jamais l'affiche précédente sous un autre titre.
 */
export const WallLine = memo(function WallLine({ line, index, height, focusPrefix, ...cell }: WallLineProps) {
  return (
    <FocusSection focusKey={gridLineKey(focusPrefix, index)} reveal={WALL_LINE_REVEAL}>
      <Rise index={index} style={[styles.line, { height }]}>
        {line.cards.map((card, i) => <Cell key={i} card={card} index={line.start + i} height={height} focusPrefix={focusPrefix} {...cell} />)}
      </Rise>
    </FocusSection>
  );
});

export type WallCellProps = Omit<WallLineProps, "line"> & { card: WallCard };

const WallCell = memo(function WallCell({ card, index, width, height, radius, focusPrefix, onPressCard, onLongPressCard, onFocusCard }: WallCellProps) {
  const focusKey = `${focusPrefix}:${index}`;
  // Vingt-quatre affiches à l'écran, sur l'aplat de la page : au repos, aucune ne se rogne.
  const { bg } = useSkin();
  const onFocusChange = useCallback((focused: boolean) => {
    if (focused) onFocusCard?.(card, index);
  }, [card, index, onFocusCard]);
  const { focused, onTargetFocusChange } = useCardFocused(focusKey, onFocusChange);
  const onPress = useCallback(() => onPressCard?.(card), [card, onPressCard]);
  const onLongPress = useCallback(() => onLongPressCard?.(card), [card, onLongPressCard]);
  return (
    <CardShell
      focusKey={focusKey}
      width={width}
      frameHeight={height}
      front={focused}
      onPress={onPressCard ? onPress : undefined}
      onLongPress={onLongPressCard ? onLongPress : undefined}
      onTargetFocusChange={onTargetFocusChange}
      accessibilityLabel={card.title}
      flightUri={card.opensWall ? null : card.posterUri}
      frame={
        <CardFrame width={width} height={height} radius={radius} focused={focused} ground={bg}>
          {card.posterUri ? <Image key={card.posterUri} source={{ uri: card.posterUri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} /> : <MissingArt title={card.title} />}
        </CardFrame>
      }
    />
  );
});

/** Une seule façon par appareil. */
const Cell = NATIVE_RING ? WallSlotCell : WallCell;

const styles = StyleSheet.create({
  // Les affiches à leurs colonnes ; le débord laisse la place au cadre blanc.
  line: { flexDirection: "row", gap: GRID_GAP, alignItems: "flex-start", overflow: "visible" },
});
