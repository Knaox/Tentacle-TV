import { memo, useCallback, useMemo } from "react";
import { MediaCard } from "../cards/MediaCard";
import type { CardModel } from "../cards/cardTypes";
import type { MediaTrackProps } from "./mediaTrackTypes";

/** Une carte d'une rangée, ses gestionnaires liés à SA carte une fois pour toutes. */
export const MediaRowCard = memo(function MediaRowCard({ card, index, rowKey, variant, width, onPressCard, onLongPressCard, onItemFocus }: {
  card: CardModel;
  index: number;
} & Pick<MediaTrackProps, "rowKey" | "variant" | "width" | "onPressCard" | "onLongPressCard" | "onItemFocus">) {
  const onPress = useMemo(() => (onPressCard ? () => onPressCard(card) : undefined), [onPressCard, card]);
  const onLongPress = useMemo(() => (onLongPressCard ? () => onLongPressCard(card) : undefined), [onLongPressCard, card]);
  const onFocusChange = useCallback((focused: boolean) => onItemFocus(index, focused, card), [onItemFocus, index, card]);
  return (
    <MediaCard card={card} focusKey={`${rowKey}:${index}`} onPress={onPress} onLongPress={onLongPress} onFocusChange={onFocusChange} variant={variant} width={width} />
  );
});
