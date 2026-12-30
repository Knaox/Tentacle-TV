import { memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { SvgXml } from "react-native-svg";
import { useEntrance, useMotion } from "../../motion/useMotion";
import { MASCOT_BODY, MASCOT_BOX, MASCOT_EYES, MASCOT_HEAD, MASCOT_HEAD_CLIP, MASCOT_HEAD_SAD, MASCOT_INK, MASCOT_SCREEN } from "./mascotArt.generated";

/**
 * LA MASCOTTE QUI TIENT L'ÉCRAN du jumelage, à droite, en pied : le QR code (ou
 * le code, une attente, une alerte) se pose dessus. Son dessin vient de
 * `brand/` (`screen_mascot.py`) ; rien ne s'en retouche ici.
 *
 * Sur Apple TV elle monte avec son écran, puis passe la tête par-dessus, et
 * regarde ce qu'elle tient. `sad` : elle fait la moue (échec, refus, code
 * expiré). Une fois posée, rien ne bouge plus : aucune boucle.
 */

const WIDTH = 883;
const UNIT = WIDTH / MASCOT_BOX.width;
const HEIGHT = MASCOT_BOX.height * UNIT;
const HEAD_HEIGHT = MASCOT_HEAD_CLIP * UNIT;
const HEAD_RISE = 96;

/** Où elle tient ce qu'on lui donne : la feuille, un peu à l'intérieur du cadre. */
export const SHEET_SIZE = 500;
const SCREEN = { left: MASCOT_SCREEN.x * UNIT, top: MASCOT_SCREEN.y * UNIT, size: MASCOT_SCREEN.size * UNIT };
const INSET = (SCREEN.size - SHEET_SIZE) / 2;

export const MascotScreen = memo(function MascotScreen({ sad = false, children }: { sad?: boolean; children?: ReactNode }) {
  const risen = useEntrance("panel");
  const peeked = useEntrance("panel", 90);
  const looking = useMotion(!sad, "reveal");
  const rise = useAnimatedStyle(() => ({ transform: [{ translateY: HEIGHT * (1 - risen.value) }] }));
  const peek = useAnimatedStyle(() => ({ transform: [{ translateY: HEAD_RISE * (1 - peeked.value) }] }));
  // Elle regarde son écran ; en peine, droit devant elle.
  const gaze = useAnimatedStyle(() => ({ transform: [{ translateY: 9 * looking.value }] }));
  return (
    <Animated.View pointerEvents="none" style={[styles.mascot, rise]}>
      <SvgXml xml={MASCOT_BODY} width={WIDTH} height={HEIGHT} />
      <View style={styles.sheet}>{children}</View>
      <View style={styles.neck}>
        <Animated.View style={peek}>
          <SvgXml xml={sad ? MASCOT_HEAD_SAD : MASCOT_HEAD} width={WIDTH} height={HEIGHT} />
          <Animated.View style={[StyleSheet.absoluteFill, gaze]}>
            {MASCOT_EYES.map((eye) => (
              <View key={eye.x}>
                <Dot x={eye.x} y={eye.y} r={eye.r} color={MASCOT_INK} />
                <Dot x={eye.glint.x} y={eye.glint.y} r={eye.glint.r} color="#fff" />
              </View>
            ))}
          </Animated.View>
        </Animated.View>
      </View>
    </Animated.View>
  );
});

function Dot({ x, y, r, color }: { x: number; y: number; r: number; color: string }) {
  const size = 2 * r * UNIT;
  return <View style={{ position: "absolute", left: (x - r) * UNIT, top: (y - r) * UNIT, width: size, height: size, borderRadius: size / 2, backgroundColor: color }} />;
}

const styles = StyleSheet.create({
  mascot: { position: "absolute", right: 0, top: -2, width: WIDTH, height: HEIGHT },
  sheet: { position: "absolute", left: SCREEN.left + INSET, top: SCREEN.top + INSET, width: SHEET_SIZE, height: SHEET_SIZE },
  neck: { position: "absolute", left: 0, top: 0, width: WIDTH, height: HEAD_HEIGHT, overflow: "hidden" },
});
