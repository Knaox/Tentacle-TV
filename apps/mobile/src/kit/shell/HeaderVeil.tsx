/**
 * Les voiles sous les pièces du haut : ce qui passe dessous s'efface avant de s'y mêler. Sur l'image d'une scène, la
 * couleur de la scène ; sur la page, celle de la page. En clair les deux ne se fondent JAMAIS l'un dans l'autre (du
 * sombre au clair, on passerait par un gris) : chacun s'arrête au bord de la page et suit ce bord. Deux translations
 * opposées le découpent, jamais une hauteur. En sombre, la page a le ton du bas de l'image : un seul voile suffit.
 */
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, useDerivedValue } from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { SkinFade } from "../components/SkinGradient";
import { clamp } from "../motion/springConfig";
import { NO_SCENE, useSkin } from "../theme";
import type { PageUnder } from "./pageUnder";
import { headerFootprint } from "./useShellInsets";

/** Où un voile commence, et sur quelle distance il se pose. */
const FROM = 8;
const SPAN = 60;
/** Ce que le voile dépasse sous les pièces, en s'éteignant. */
const TAIL = 26;

export function HeaderVeil({ page: { scrollY, edge } }: { page: PageUnder }) {
  const light = useSkin().mode === "light";
  const height = headerFootprint(useSafeAreaInsets().top, false);
  const tall = height + TAIL;

  /** Ce que la scène occupe encore du voile, depuis le haut. */
  const scene = useDerivedValue(() => {
    const { at } = edge.value;
    return !light || at === NO_SCENE ? 0 : Math.min(tall, Math.max(0, at - scrollY.value));
  }, [light, tall, edge, scrollY]);

  const pageStyle = useAnimatedStyle(() => {
    const from = !light || edge.value.at === NO_SCENE ? FROM : edge.value.at - height;
    return { opacity: clamp((scrollY.value - from) / SPAN), transform: [{ translateY: scene.value }] };
  }, [light, height, edge, scrollY]);
  const pageInner = useAnimatedStyle(() => ({ transform: [{ translateY: -scene.value }] }));
  const sceneStyle = useAnimatedStyle(() => ({ opacity: clamp((scrollY.value - FROM) / SPAN), transform: [{ translateY: scene.value - tall }] }), [tall, scrollY]);
  const sceneInner = useAnimatedStyle(() => ({ transform: [{ translateY: tall - scene.value }] }), [tall]);

  return (
    <View pointerEvents="none" style={[st.veil, { height: tall }]}>
      {light ? (
        <Animated.View style={[st.window, sceneStyle]}>
          <Animated.View style={[StyleSheet.absoluteFill, sceneInner]}><SkinFade role="stage" alphas={ALPHAS} at={AT} style={StyleSheet.absoluteFill} /></Animated.View>
        </Animated.View>
      ) : null}
      <Animated.View style={[st.window, pageStyle]}>
        <Animated.View style={[StyleSheet.absoluteFill, pageInner]}><SkinFade role="bg" alphas={ALPHAS} at={AT} style={StyleSheet.absoluteFill} /></Animated.View>
      </Animated.View>
    </View>
  );
}

const ALPHAS = [1, 0.96, 0] as const;
const AT = [0, 0.66, 1] as const;

const st = StyleSheet.create({
  veil: { position: "absolute", top: 0, left: 0, right: 0, zIndex: 20, overflow: "hidden" },
  window: { ...StyleSheet.absoluteFillObject, overflow: "hidden" },
});
