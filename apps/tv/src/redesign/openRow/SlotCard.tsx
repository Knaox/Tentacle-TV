import { memo, useCallback, useMemo, type RefObject } from "react";
import { StyleSheet, View } from "react-native";
import type { OpenCardMetrics } from "@tentacle-tv/tv-core";
import type { CardModel } from "../cards/cardTypes";
import { CardTarget } from "../focus/FocusTarget";
import { FocusFace } from "../focus/FocusFace";
import type { TrackHandle } from "../rows/CullingTrack";
import { skinOfPalette } from "../skin/artworkSkin";
import { BRAND_SKIN } from "../skin/skin";
import { useSkin, useSkinColors } from "../skin/SkinProvider";
import { OpenPoster } from "./OpenPoster";
import { SlotVisual } from "./SlotVisual";
import { useSlotOpening } from "./useSlotOpening";

/**
 * Une carte d'une rangée qui s'ouvre, sur Android TV — le dessin d'`OpenCard`
 * (artefact « Mue TV », `.card`), réduit à ce qui se voit : au repos, quatre
 * vues et aucune valeur animée. Le cadre blanc et ce qui bouge autour d'elle sont
 * au natif (`FocusFace`, `OpenRowMotion`) ; elle ne se redessine que pour
 * s'ouvrir, quand le focus a tenu (`useSlotOpening`), et pour changer de titre
 * quand sa vue est reprise plus loin dans la rangée.
 *
 * Sa place est ABSOLUE (son rang) : la piste la reconnaît à son bord gauche.
 */
/** La vue que la piste native habille quand la carte s'ouvre (`OpenRowMotion.FACE_ID`). */
const FACE_ID = "open:face";

export const SlotCard = memo(function SlotCard({ card, index, rowKey, metrics, track, onPressCard, onLongPressCard, onFocusCard }: {
  card: CardModel;
  index: number;
  rowKey: string;
  metrics: OpenCardMetrics;
  track: RefObject<TrackHandle | null>;
  onPressCard?: (card: CardModel) => void;
  onLongPressCard?: (card: CardModel) => void;
  onFocusCard: (index: number, card: CardModel) => void;
}) {
  const { height, posterWidth: width, openWidth, posterRadius: radius } = metrics;
  const left = index * metrics.step;
  const focusKey = `${rowKey}:${index}`;
  const { open, onTargetFocusChange } = useSlotOpening({ card, index, left, focusKey, track, onFocusCard });
  const onPress = useMemo(() => (onPressCard && !card.ghost ? () => onPressCard(card) : undefined), [onPressCard, card]);
  const onLongPress = useMemo(() => (onLongPressCard && !card.ghost ? () => onLongPressCard(card) : undefined), [onLongPressCard, card]);
  const bg2 = useGround(card);
  const face = useCallback(
    () => (
      <FocusFace nativeID={FACE_ID} width={width} height={height} radius={radius} color={bg2}>
        {card.absent ? (
          // Une affiche grisée et son voile ne savent pas s'arrondir seuls.
          <View style={[StyleSheet.absoluteFill, styles.clip, { borderRadius: radius }]}><OpenPoster card={card} width={width} height={height} focused={open} /></View>
        ) : (
          <OpenPoster card={card} width={width} height={height} radius={radius} focused={false} />
        )}
      </FocusFace>
    ),
    [width, height, radius, bg2, card, open],
  );
  return (
    <View collapsable={false} style={[styles.cell, { left, width, height }]}>
      {/* Dessinée SOUS la cible : rien ne la recouvre. */}
      {open ? <View pointerEvents="none" style={[styles.body, { width: openWidth, height }]}><SlotVisual card={card} metrics={metrics} /></View> : null}
      <CardTarget focusKey={focusKey} onPress={onPress} onLongPress={onLongPress} onFocusChange={onTargetFocusChange} accessibilityLabel={card.title} style={StyleSheet.absoluteFill}>
        {face}
      </CardTarget>
    </View>
  );
});

/**
 * L'aplat derrière l'affiche : celui de la page, que l'image recouvre aussitôt. La couleur du
 * film, tirée de son empreinte, ne se calcule que pour une carte sans image, où elle se voit :
 * une rangée tenue en faisait une par pas.
 */
function useGround(card: CardModel): string {
  const { bg2: page, fill } = useSkin();
  const pictured = (card.posterUri ?? card.landscapeUri) !== undefined;
  const own = useSkinColors(useMemo(() => (pictured ? BRAND_SKIN : skinOfPalette(card.palette)), [pictured, card.palette])).bg2;
  return card.ghost ? fill : pictured ? page : own;
}

const styles = StyleSheet.create({
  cell: { position: "absolute", top: 0 },
  body: { position: "absolute", left: 0, top: 0 },
  clip: { overflow: "hidden" },
});
