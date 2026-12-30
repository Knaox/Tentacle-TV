import { memo, useCallback, useLayoutEffect, useRef } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle, useReducedMotion, useSharedValue } from "react-native-reanimated";
import { FocusTarget } from "../focus/FocusTarget";
import { motionTo } from "../motion/motion";
import { useEntrance, useMotion } from "../motion/useMotion";
import { ProgressBar } from "../controls/ProgressBar";
import { FOCUS_INK, FOCUS_INK_SOFT, FOCUS_WHITE } from "../skin/skin";
import { useSkin } from "../skin/SkinProvider";
import { fonts } from "../theme/tokens";
import { ArrivalArtwork } from "./ArrivalArtwork";
import { RequestStateLine } from "./RequestStateLine";
import type { RequestItemModel } from "./requestTypes";
import { useArrivalPercent } from "./useArrivalPercent";

/**
 * Une demande de la liste, en LECTURE SEULE : sa petite affiche — grise, elle
 * reprend sa couleur au prorata de l'avancement, le camembert au centre
 * (`ArrivalArtwork`) —, le titre, l'année et les saisons, puis à droite où elle
 * en est (`RequestStateLine`) et, en route, sa jauge : la même seconde partout.
 * OK n'y fait rien ; le focus, quand l'intégration le permet (une longue
 * liste), fait défiler et choisit l'affiche montrée en grand (`onFocused`).
 * Focalisée, elle est blanche, comme toute ligne.
 *
 * Mouvement : une demande arrivée prend d'abord toute sa couleur, son
 * camembert s'efface (« Disponible ») ; puis elle SORT en douceur (`leaving` :
 * elle s'efface, infocalisable), et les suivantes remontent à leur place ;
 * une demande nouvelle (`fresh`) entre en fondu. Transform et opacité seulement.
 */

export const ROW_HEIGHT = 136;
export const ROW_GAP = 8;
export const ROW_PITCH = ROW_HEIGHT + ROW_GAP;
const POSTER = { width: 80, height: 120 };
/** Le camembert au centre de la petite affiche. */
const SIGN = 36;
const RADIUS = 26;

export const requestRowKey = (key: string) => `requests:row:${key}`;

export interface RequestRowProps {
  item: RequestItemModel;
  index: number;
  leaving: boolean;
  fresh: boolean;
  /** La ligne prend le focus : son affiche se montre en grand. */
  onFocused?: (key: string) => void;
}

export const RequestRow = memo(function RequestRow({ item, index, leaving, fresh, onFocused }: RequestRowProps) {
  const onFocusChange = useCallback((focused: boolean) => (focused ? onFocused?.(item.key) : undefined), [onFocused, item.key]);
  const reduced = useReducedMotion();
  const presence = useMotion(!leaving, "veil");
  const entrance = useEntrance("reveal");
  const arrival = fresh ? entrance : null;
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
  const motion = useAnimatedStyle(() => {
    const shown = presence.value * (arrival ? arrival.value : 1);
    return { opacity: shown, transform: [{ translateY: shift.value }, { scale: 0.97 + 0.03 * shown }] };
  });
  return (
    <Animated.View style={motion}>
      <FocusTarget focusKey={requestRowKey(item.key)} form="row" disabled={leaving} onFocusChange={onFocusChange} accessibilityLabel={describe(item)}>
        {(focused) => <Body item={item} focused={focused} />}
      </FocusTarget>
    </Animated.View>
  );
});

function describe(item: RequestItemModel): string {
  return [item.title, item.detail, item.stateLabel, item.percentLabel].filter(Boolean).join(", ");
}

function Body({ item, focused }: { item: RequestItemModel; focused: boolean }) {
  const { ink, ink3 } = useSkin();
  // Une seule projection pour la ligne : le camembert, la jauge et le pour cent écrit disent la même chose.
  const percent = useArrivalPercent(item.arrival);
  const arriving = item.arrival.state === "arriving" && percent !== null;
  return (
    <View style={[styles.row, focused && styles.lit]}>
      <View style={styles.poster}>
        <ArrivalArtwork
          uri={item.imageUri ?? undefined}
          width={POSTER.width}
          height={POSTER.height}
          arrival={item.arrival}
          percent={percent}
          signSize={SIGN}
        />
      </View>
      <View style={styles.texts}>
        <Text style={[styles.title, { color: focused ? FOCUS_INK : ink }]} numberOfLines={1}>{item.title}</Text>
        {item.detail ? <Text style={[styles.detail, { color: focused ? FOCUS_INK_SOFT : ink3 }]} numberOfLines={1}>{item.detail}</Text> : null}
        {arriving ? (
          <View style={styles.gauge}>
            <ProgressBar value={percent / 100} onWhite={focused} />
          </View>
        ) : null}
      </View>
      <RequestStateLine item={item} percent={percent} focused={focused} />
    </View>
  );
}

const styles = StyleSheet.create({
  row: { height: ROW_HEIGHT, flexDirection: "row", alignItems: "center", gap: 26, paddingLeft: 10, paddingRight: 26, borderRadius: RADIUS },
  lit: { backgroundColor: FOCUS_WHITE },
  poster: { ...POSTER, borderRadius: 14, overflow: "hidden" },
  texts: { flex: 1 },
  title: { ...fonts.text[600], fontSize: 30, lineHeight: 38 },
  detail: { ...fonts.text[500], fontSize: 24, lineHeight: 32 },
  gauge: { marginTop: 12, maxWidth: 420 },
});
