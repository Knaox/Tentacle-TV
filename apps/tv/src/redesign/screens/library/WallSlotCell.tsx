import { memo, useCallback, useMemo } from "react";
import { CardPicture } from "../../cards/CardPicture";
import { MissingArt } from "../../cards/MediaCard";
import { FocusFace } from "../../focus/FocusFace";
import { CardTarget } from "../../focus/FocusTarget";
import { useSkin } from "../../skin/SkinProvider";
import type { WallCellProps } from "./WallLine";

/**
 * Une affiche du mur sur Android TV : sa cible et son image, rien d'autre — ni
 * légende ni marques à placer, le cadre du focus est au natif (`FocusFace`). Un pas
 * de BAS en remplit huit : chaque vue de moins compte huit fois.
 */
export const WallSlotCell = memo(function WallSlotCell({ card, index, width, height, radius, focusPrefix, onPressCard, onLongPressCard, onFocusCard }: WallCellProps) {
  const { bg2 } = useSkin();
  const onFocusChange = useCallback((focused: boolean) => {
    if (focused) onFocusCard?.(card, index);
  }, [card, index, onFocusCard]);
  const onPress = useMemo(() => (onPressCard ? () => onPressCard(card) : undefined), [card, onPressCard]);
  const onLongPress = useMemo(() => (onLongPressCard ? () => onLongPressCard(card) : undefined), [card, onLongPressCard]);
  const size = useMemo(() => ({ width, height }), [width, height]);
  const { posterUri, title } = card;
  const face = useCallback(
    () => (
      <FocusFace width={width} height={height} radius={radius} color={bg2}>
        {posterUri ? <CardPicture uri={posterUri} radius={radius} /> : <MissingArt title={title} />}
      </FocusFace>
    ),
    [width, height, radius, bg2, posterUri, title],
  );
  return (
    <CardTarget focusKey={`${focusPrefix}:${index}`} onPress={onPress} onLongPress={onLongPress} onFocusChange={onFocusChange} accessibilityLabel={title} style={size}>
      {face}
    </CardTarget>
  );
});
