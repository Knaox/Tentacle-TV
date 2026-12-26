/**
 * L'image d'origine, posée sur la page au départ : c'est elle qui grandit, la page paraît dessous avant la
 * moitié du chemin. Au retour, elle revient couvrir la page qui se range. Même cadrage que la carte.
 */
import { StyleSheet } from "react-native";
import { Image } from "expo-image";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { useTheme } from "@/theme";
import { INK } from "../theme/inkFace";
import type { MotionEntry } from "./motionEntry";
import { zoomFrame, type Stage } from "./zoomGeometry";

export function Lens({ entry, stage }: { entry: MotionEntry; stage: Stage }) {
  const { p, rect, settled, how, hold, radius, image, aspect, departure, scene } = entry;
  const style = useAnimatedStyle(() => {
    const f = zoomFrame(p.value, rect.value, radius, 0, 0, stage);
    // La largeur que la page montre, et la forme de la carte où elle se range : deux échelles, jamais une taille animée.
    const shown = (stage.width - f.trim) / stage.width;
    return {
      opacity: Math.max(hold.value, settled.value === 1 || how.value !== "zoom" ? 0 : f.lens),
      transform: [{ translateX: f.trim / 2 }, { scaleX: shown }, { scaleY: shown * (rect.value.h / rect.value.w / aspect) }],
    };
  }, [stage, radius, aspect]);
  if (!image) return null;
  const height = stage.width * aspect;
  return (
    <>
      {scene && height < stage.height ? <Plate hold={hold} top={height - 1} onPage={height > stage.height * PAGE_FROM} /> : null}
      <Animated.View pointerEvents="none" style={[styles.lens, { width: stage.width, height }, style]}>
        <Image
          source={image} style={StyleSheet.absoluteFill} contentFit="cover" transition={0} priority="high" cachePolicy="memory-disk"
          onDisplay={departure.painted}
        />
      </Animated.View>
    </>
  );
}

/** Une affiche finit à peu près où finit la scène ; une vignette large s'arrête bien au-dessus. */
const PAGE_FROM = 0.55;

/**
 * Sous l'image qui attend le décor, rien de la page : son bas couperait un bouton en deux. Un fond uni, qui se lève avec
 * elle, de la couleur de ce qui viendra là : la page sous une affiche, la scène sous une vignette. En clair, un fond
 * sombre à la place de la page ferait un éclair en se levant, et griserait un moment le verre de la barre.
 */
function Plate({ hold, top, onPage }: { hold: MotionEntry["hold"]; top: number; onPage: boolean }) {
  const light = useTheme().scheme === "light";
  const style = useAnimatedStyle(() => ({ opacity: hold.value }));
  const ink = (light ? INK.light : undefined) ?? INK.dark;
  const backgroundColor = onPage ? ink.bg : ink.stage;
  return <Animated.View pointerEvents="none" style={[styles.plate, { top, backgroundColor }, style]} />;
}

const styles = StyleSheet.create({
  lens: { position: "absolute", left: 0, top: 0, transformOrigin: "0% 0%" },
  plate: { position: "absolute", left: 0, right: 0, bottom: 0 },
});
