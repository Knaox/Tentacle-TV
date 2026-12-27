/**
 * LE RUBAN DE COULEURS d'une bibliothèque rangée par couleur : chaque titre y a son trait, dans l'ordre du mur. Le doigt
 * glisse dessus : le trait visé s'élargit, dit son nom, et le mur y défile. Debout au bord droit d'un téléphone, couché
 * sous le titre sur une tablette. Tant que des affiches restent à lire, il se remplit.
 */
import { memo, useCallback, useMemo, useRef, useState } from "react";
import { StyleSheet, View, type LayoutChangeEvent, type StyleProp, type ViewStyle } from "react-native";
import { Gesture, GestureDetector } from "react-native-gesture-handler";
import Animated, { runOnJS, useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import type { WallRibbon } from "@tentacle-tv/core/generated/WallRibbon";
import { useTranslation } from "react-i18next";
import { ColorRibbon, Glass, Txt, glassInks, useSkin } from "@/kit";
import { timeTo } from "@/kit/motion";
import { haptic } from "@/utils/haptics";
import { bandAt } from "./wallKeys";

interface ColorSpineProps {
  ribbon: WallRibbon;
  /** Les tuiles dans l'ordre du mur : les `ribbon.read` premières ont leur trait. */
  tiles: readonly TitleTile[];
  vertical: boolean;
  /** Le rang du titre visé ; -1 : le doigt s'est levé. */
  onAim: (index: number) => void;
  /** Le même, sur le fil d'interface : le mur y défile. Un worklet. */
  follow: (index: number) => void;
  style?: StyleProp<ViewStyle>;
}

/** Au repos, et sous le doigt. */
const THIN = 14;
const HELD = 30;
/** Couché, sur une tablette. */
export const LYING = 64;
/** Le trait visé : assez large pour se voir parmi trois mille. */
const BAND = 34;
/** Entre deux noms dits, deux vibrations. */
const PACE_MS = 70;
/** La zone du doigt, plus large que le trait. */
const REACH = 36;

export const ColorSpine = memo(function ColorSpine({ ribbon, tiles, vertical, onAim, follow, style }: ColorSpineProps) {
  const { t } = useTranslation("library");
  const { mode } = useSkin();
  const [aimed, setAimed] = useState(-1);
  const long = useSharedValue(1);
  const along = useSharedValue(0);
  const held = useSharedValue(0);
  const last = useSharedValue(-1);
  const { read, total, perTitle, colors } = ribbon;
  // Debout, vingt points par titre : une couleur chacun. Couché, toutes celles de son affiche.
  const drawn = vertical ? ribbon.whole : colors;

  // Le doigt va plus vite que React : une réponse de temps en temps, au dernier titre visé.
  const next = useRef<number | null>(null);
  const aim = useCallback((index: number) => {
    const waiting = next.current !== null;
    next.current = index;
    if (waiting) return;
    setTimeout(() => {
      const at = next.current ?? -1;
      next.current = null;
      setAimed(at);
      if (at >= 0) haptic("select");
      onAim(at);
    }, PACE_MS);
  }, [onAim]);

  const gesture = useMemo(() => {
    const move = (at: number) => {
      "worklet";
      along.value = Math.min(long.value, Math.max(0, at));
      const index = bandAt(along.value / Math.max(1, long.value), read, total);
      if (index === last.value) return;
      last.value = index;
      if (index >= 0) follow(index);
      runOnJS(aim)(index);
    };
    return Gesture.Pan()
      .minDistance(0)
      .shouldCancelWhenOutside(false)
      .onBegin((event) => { held.value = timeTo(1, 220); move(vertical ? event.y : event.x); })
      .onUpdate((event) => move(vertical ? event.y : event.x))
      .onFinalize(() => {
        held.value = timeTo(0, 320);
        last.value = -1;
        runOnJS(aim)(-1);
      });
  }, [vertical, read, total, aim, follow, along, long, held, last]);

  const measure = useCallback((event: LayoutChangeEvent) => {
    const { width, height } = event.nativeEvent.layout;
    long.value = vertical ? height : width;
  }, [vertical, long]);

  const body = useAnimatedStyle(() => (vertical ? { width: THIN + held.value * (HELD - THIN) } : { height: LYING }));
  const band = useAnimatedStyle(() => {
    const from = Math.min(long.value - BAND, Math.max(0, along.value - BAND / 2));
    return { opacity: held.value, transform: vertical ? [{ translateY: from }] : [{ translateX: from }] };
  });
  const name = useAnimatedStyle(() => ({
    opacity: held.value,
    transform: vertical ? [{ translateY: Math.min(long.value - 62, Math.max(0, along.value - 31)) }] : [{ translateX: Math.min(long.value - 240, Math.max(0, along.value - 120)) }],
  }));

  const tile = aimed >= 0 ? tiles[aimed] : undefined;
  const tints = useMemo(() => (aimed >= 0 ? colors.slice(aimed * perTitle, (aimed + 1) * perTitle) : []), [aimed, colors, perTitle]);
  const filled = `${Math.min(100, (read / Math.max(1, total)) * 100)}%` as const;
  return (
    <View style={[vertical ? st.standing : st.lying, style]} pointerEvents="box-none">
      <GestureDetector gesture={gesture}>
        <View
          onLayout={measure} accessible accessibilityRole="adjustable" accessibilityLabel={t("browseByColor")}
          style={vertical ? st.reachStanding : st.reachLying}
        >
          <Animated.View style={[vertical ? st.thin : st.wide, body]}>
            <Rest />
            <ColorRibbon colors={drawn} vertical={vertical} height={vertical ? HELD : LYING} radius={0} style={vertical ? { height: filled, width: "100%" } : { width: filled }} />
            {tile ? (
              <Animated.View style={[vertical ? st.bandStanding : st.bandLying, band]}>
                <ColorRibbon colors={tints} vertical={vertical} height={vertical ? HELD : LYING} radius={0} style={StyleSheet.absoluteFill} />
              </Animated.View>
            ) : null}
          </Animated.View>
        </View>
      </GestureDetector>
      {tile ? (
        <Animated.View pointerEvents="none" style={[vertical ? st.nameStanding : st.nameLying, name]}>
          <Glass radius={18} />
          <Txt kind="strong" lines={1}>{tile.title}</Txt>
          {tile.year ? <Txt kind="note" tone={glassInks(mode).word} num>{String(tile.year)}</Txt> : null}
        </Animated.View>
      ) : null}
    </View>
  );
});

/** Ce qui reste à lire. */
function Rest() {
  const { styles } = useSkin();
  return <Animated.View style={[StyleSheet.absoluteFill, styles.fill.fill2]} />;
}

const st = StyleSheet.create({
  standing: { flexDirection: "row", justifyContent: "flex-end" },
  lying: { height: LYING },
  reachStanding: { width: REACH, height: "100%", alignItems: "flex-end" },
  reachLying: { width: "100%", height: LYING },
  thin: { height: "100%", borderRadius: 9, overflow: "hidden" },
  wide: { width: "100%", borderRadius: 16, overflow: "hidden" },
  bandStanding: { position: "absolute", left: 0, right: 0, top: 0, height: BAND },
  bandLying: { position: "absolute", top: 0, bottom: 0, left: 0, width: BAND },
  nameStanding: { position: "absolute", right: HELD + 14, top: 0, maxWidth: 220, minHeight: 56, paddingHorizontal: 16, paddingVertical: 9, justifyContent: "center" },
  nameLying: { position: "absolute", left: 0, top: -72, width: 240, minHeight: 60, paddingHorizontal: 18, paddingVertical: 10, alignItems: "center", justifyContent: "center" },
});
