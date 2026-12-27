/**
 * LE RUBAN DE COULEURS d'une bibliothèque rangée par couleur : chaque titre y a son trait, dans l'ordre du mur. Le doigt
 * glisse dessus : le trait visé s'élargit, dit son nom, et le mur y défile. Debout dans la marge d'un téléphone, couché
 * sous le titre sur une tablette. Tant que des affiches restent à lire, il se remplit.
 */
import { memo, useCallback, useMemo } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import { GestureDetector } from "react-native-gesture-handler";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import type { WallRibbon } from "@tentacle-tv/core/generated/WallRibbon";
import { useTranslation } from "react-i18next";
import { ColorRibbon, useSkin } from "@/kit";
import { EdgeBubble } from "./EdgeBubble";
import { EDGE_REACH } from "./edge";
import { useEdgeTouch } from "./useEdgeTouch";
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
  /** Le premier titre montré, tenu sur le fil d'interface : un cran dit où l'on en est. */
  here?: SharedValue<number>;
  style?: StyleProp<ViewStyle>;
}

/** Au repos, et sous le doigt. */
const THIN = 9;
const HELD = 30;
/** Couché, sur une tablette. */
export const LYING = 64;
/** Le trait visé : assez large pour se voir parmi trois mille. */
const BAND = 34;

export const ColorSpine = memo(function ColorSpine({ ribbon, tiles, vertical, onAim, follow, here, style }: ColorSpineProps) {
  const { t } = useTranslation("library");
  const { read, total, perTitle, colors } = ribbon;
  // Debout, neuf points par titre : une couleur chacun. Couché, toutes celles de son affiche.
  const drawn = vertical ? ribbon.whole : colors;
  const spot = useCallback((at: number) => {
    "worklet";
    return bandAt(at, read, total);
  }, [read, total]);
  const touch = useEdgeTouch({ vertical, spot, follow, onAim });
  const { aimed, long, along, held } = touch;

  const body = useAnimatedStyle(() => (vertical ? { width: THIN + held.value * (HELD - THIN) } : { height: LYING }));
  const band = useAnimatedStyle(() => {
    const from = Math.min(long.value - BAND, Math.max(0, along.value - BAND / 2));
    return { opacity: held.value, transform: vertical ? [{ translateY: from }] : [{ translateX: from }] };
  });
  const place = useAnimatedStyle(() => ({
    opacity: (here?.value ?? 0) > 0 ? 1 - held.value : 0,
    transform: [{ translateY: ((here?.value ?? 0) / Math.max(1, total)) * long.value - NOTCH / 2 }],
  }), [total]);

  const tile = aimed >= 0 ? tiles[aimed] : undefined;
  const tints = useMemo(() => (aimed >= 0 ? colors.slice(aimed * perTitle, (aimed + 1) * perTitle) : []), [aimed, colors, perTitle]);
  const filled = `${Math.min(100, (read / Math.max(1, total)) * 100)}%` as const;
  return (
    <View style={[vertical ? st.standing : st.lying, style]} pointerEvents="box-none">
      <GestureDetector gesture={touch.gesture}>
        <View
          onLayout={touch.measure} accessible accessibilityRole="adjustable" accessibilityLabel={t("browseByColor")}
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
          {vertical && here ? <Notch style={place} /> : null}
        </View>
      </GestureDetector>
      {tile ? <EdgeBubble touch={touch} vertical={vertical} tile={tile} away={HELD + 14} /> : null}
    </View>
  );
});

const NOTCH = 6;

/** Où l'on en est dans la bibliothèque : un cran à l'encre, cerné de la page, qui se lit sur toutes les couleurs. */
function Notch({ style }: { style: object }) {
  const { styles } = useSkin();
  return <Animated.View pointerEvents="none" style={[st.notch, styles.fill.bg, style]}><Animated.View style={[st.notchInk, styles.fill.ink]} /></Animated.View>;
}

/** Ce qui reste à lire. */
function Rest() {
  const { styles } = useSkin();
  return <Animated.View style={[StyleSheet.absoluteFill, styles.fill.fill2]} />;
}

const st = StyleSheet.create({
  standing: { flexDirection: "row", justifyContent: "flex-end" },
  lying: { height: LYING },
  reachStanding: { width: EDGE_REACH, height: "100%", alignItems: "flex-end" },
  reachLying: { width: "100%", height: LYING },
  thin: { height: "100%", borderRadius: 9, overflow: "hidden" },
  wide: { width: "100%", borderRadius: 16, overflow: "hidden" },
  bandStanding: { position: "absolute", left: 0, right: 0, top: 0, height: BAND },
  bandLying: { position: "absolute", top: 0, bottom: 0, left: 0, width: BAND },
  notch: { position: "absolute", right: -2, top: 0, width: THIN + 4, height: NOTCH, borderRadius: 3, padding: 1.5 },
  notchInk: { flex: 1, borderRadius: 2 },
});
