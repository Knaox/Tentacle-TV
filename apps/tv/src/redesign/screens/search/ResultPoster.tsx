import { memo, useCallback, type ReactNode } from "react";
import { Image, StyleSheet, Text, View } from "react-native";
import { CardFrame } from "../../cards/CardFrame";
import { CardShell } from "../../cards/CardShell";
import type { CardModel } from "../../cards/cardTypes";
import { GreyscaleImage } from "../../cards/GreyscaleImage";
import { useCardFocused } from "../../cards/useCardFocused";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import { TILE } from "./searchViewModel";

/**
 * Une affiche nue des résultats (artefact « Mue TV », `.pc`) : l'image, et le
 * cadre blanc quand elle a le focus. Ni légende, ni note, ni état. Hors de la
 * bibliothèque (`card.absent`), elle est grise et assombrie, au focus aussi.
 */

/** `brightness(.75)` de l'artefact, sur l'image déjà grise. */
const ABSENT_DIM = "rgba(0,0,0,0.25)";

/** Le cadre d'une image de rangée, sa cible, et ce qui se lit dessous. */
export const ResultTile = memo(function ResultTile({ focusKey, label, onPress, onLongPress, onFocus, picture, children }: {
  focusKey: string;
  label: string;
  onPress?: () => void;
  onLongPress?: () => void;
  onFocus?: () => void;
  picture: ReactNode;
  children?: ReactNode;
}) {
  const told = useCallback((focused: boolean) => {
    if (focused) onFocus?.();
  }, [onFocus]);
  const { focused, onTargetFocusChange } = useCardFocused(focusKey, told);
  // Sur l'aplat de la page : une rangée d'affiches au repos ne demande aucune surface au rendu.
  const { bg } = useSkin();
  return (
    <CardShell
      focusKey={focusKey}
      width={TILE.width}
      frameHeight={TILE.height}
      front={focused}
      onPress={onPress}
      onLongPress={onLongPress}
      onTargetFocusChange={onTargetFocusChange}
      accessibilityLabel={label}
      frame={<CardFrame width={TILE.width} height={TILE.height} radius={TILE.radius} focused={focused} ground={bg}>{picture}</CardFrame>}
    >
      {children}
    </CardShell>
  );
});

/** Une œuvre, une personne sans image : son nom, écrit dans le cadre. */
export function TileName({ children }: { children: string }) {
  const { ink2 } = useSkin();
  return (
    <View style={styles.nameless}>
      <Text style={[styles.name, { color: ink2 }]} numberOfLines={6}>{children}</Text>
    </View>
  );
}

function Picture({ card }: { card: CardModel }) {
  const uri = card.posterUri;
  if (!uri) return <TileName>{card.title}</TileName>;
  if (!card.absent) return <Image key={uri} source={{ uri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} />;
  return (
    <>
      <GreyscaleImage key={uri} uri={uri} width={TILE.width} height={TILE.height} />
      <View style={[StyleSheet.absoluteFill, styles.dim]} />
    </>
  );
}

export const ResultPoster = memo(function ResultPoster({ card, focusKey, onPress, onLongPress, onFocus }: {
  card: CardModel;
  focusKey: string;
  onPress?: (card: CardModel) => void;
  onLongPress?: (card: CardModel) => void;
  onFocus?: () => void;
}) {
  const press = useCallback(() => onPress?.(card), [onPress, card]);
  const hold = useCallback(() => onLongPress?.(card), [onLongPress, card]);
  return (
    <ResultTile
      focusKey={focusKey}
      label={card.title}
      onPress={onPress ? press : undefined}
      onLongPress={onLongPress ? hold : undefined}
      onFocus={onFocus}
      picture={<Picture card={card} />}
    />
  );
});

const styles = StyleSheet.create({
  dim: { backgroundColor: ABSENT_DIM },
  nameless: { flex: 1, padding: 16, justifyContent: "flex-end" },
  name: { ...fonts.displayText, fontSize: 26, lineHeight: 31 },
});
