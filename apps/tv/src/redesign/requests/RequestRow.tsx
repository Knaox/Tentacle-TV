import { memo, useCallback, useLayoutEffect, useRef } from "react";
import Animated, { useAnimatedStyle, useReducedMotion, useSharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { MY_TITLE_PERCENT_KEY } from "@tentacle-tv/shared";
import { requestRowKey } from "@tentacle-tv/tv-core";
import { LIST_ROW, ListRow } from "../list/ListRow";
import { motionTo } from "../motion/motion";
import { useEntrance, useMotion } from "../motion/useMotion";
import type { RequestItemModel } from "./requestTypes";
import { useArrivalPercent } from "./useArrivalPercent";

/**
 * Une demande de la liste : LA ligne (`ListRow`), son titre, ce qu'on en sait
 * (« 1950 · Encore 12 min »), et à droite où elle en est — « 72 % » à la
 * couleur vive quand elle arrive, son état sinon. Le pour cent est celui de
 * l'instant : la même projection que la grande affiche (`useArrivalPercent`).
 *
 * Mouvement : une demande arrivée le dit d'abord (« Disponible »), puis elle
 * SORT en fondu (`leaving`, infocalisable) et les suivantes remontent à leur
 * place ; une demande nouvelle (`fresh`) entre en fondu.
 */

/** D'une ligne à la suivante : de quoi remonter d'où l'on était. */
const ROW_PITCH = LIST_ROW.noteHeight;

export interface RequestRowProps {
  item: RequestItemModel;
  index: number;
  leaving: boolean;
  fresh: boolean;
  /** La ligne prend le focus : son affiche se montre en grand. */
  onFocused?: (key: string) => void;
  onPress?: (key: string) => void;
}

export const RequestRow = memo(function RequestRow({ item, index, leaving, fresh, onFocused, onPress }: RequestRowProps) {
  const { t } = useTranslation();
  const { key, arrival } = item;
  const onFocusChange = useCallback((focused: boolean) => (focused ? onFocused?.(key) : undefined), [onFocused, key]);
  const press = useCallback(() => onPress?.(key), [onPress, key]);
  const percent = useArrivalPercent(arrival);
  const arriving = arrival.state === "arriving" && percent !== null;
  const value = arriving ? t(MY_TITLE_PERCENT_KEY, { percent: Math.floor(percent) }) : item.stateLabel;

  const reduced = useReducedMotion();
  const presence = useMotion(!leaving, "veil");
  const entrance = useEntrance("reveal");
  const arrivalIn = fresh ? entrance : null;
  // Une demande retirée plus haut : on remonte d'où l'on était.
  const shift = useSharedValue(0);
  const lastIndex = useRef(index);
  useLayoutEffect(() => {
    const moved = lastIndex.current - index;
    lastIndex.current = index;
    if (moved === 0) return;
    shift.value = moved * ROW_PITCH;
    shift.value = motionTo(0, "focus", reduced);
  }, [index, reduced, shift]);
  const motion = useAnimatedStyle(() => ({
    opacity: presence.value * (arrivalIn ? arrivalIn.value : 1),
    transform: [{ translateY: shift.value }],
  }));
  return (
    <Animated.View style={motion}>
      <ListRow
        focusKey={requestRowKey(key)}
        title={item.title}
        note={item.detail ?? undefined}
        value={value}
        valueActive={arriving || arrival.state === "arrived"}
        disabled={leaving}
        accessibilityLabel={[item.title, item.detail, item.stateLabel, item.percentLabel].filter(Boolean).join(", ")}
        onPress={press}
        onFocusChange={onFocusChange}
      />
    </Animated.View>
  );
});
