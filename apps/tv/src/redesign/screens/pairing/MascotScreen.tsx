import { memo, useLayoutEffect, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle, useSharedValue, withDelay, withSpring } from "react-native-reanimated";
import { SvgXml } from "react-native-svg";
import { TV_MOTION } from "@tentacle-tv/theme";
import { useCalm } from "../../motion/calm";
import { MOTION_ENABLED, springOf } from "../../motion/motion";
import { useStill } from "../../motion/stillness";
import { RENDER } from "../../render/renderProfile";
import {
  MASCOT_BODY, MASCOT_BODY_BOX, MASCOT_BOX, MASCOT_EYES, MASCOT_HEAD, MASCOT_HEAD_BOX, MASCOT_HEAD_CLIP, MASCOT_HEAD_SAD, MASCOT_INK,
} from "./mascotArt.generated";
import { useMascotGaze, usePupil, type MascotGaze } from "./mascotEyes";

/**
 * LA MASCOTTE QUI TIENT L'ÉCRAN du jumelage, à droite, en pied : le QR code (ou
 * une attente, une alerte) se pose dessus. Son dessin vient de `brand/`
 * (`screen_mascot.py`), chaque pièce rognée à ce qui se voit ; rien ne s'en
 * retouche ici.
 *
 * Sur Apple TV elle monte avec son écran, puis passe la tête par-dessus, et
 * regarde où l'on doit regarder (`mascotEyes`). `sad` : elle fait la moue
 * (échec, refus, code expiré). `glad` : elle regarde ce qu'elle tient.
 */

const WIDTH = 883;
const UNIT = WIDTH / MASCOT_BOX.width;
const HEIGHT = MASCOT_BOX.height * UNIT;
/** D'où elle monte, en points ; et sa tête, en unités du dessin, de derrière l'écran. */
const RISE = 1000;
const HEAD_RISE = 96 * UNIT;

/** Où elle tient ce qu'on lui donne : la feuille, un peu à l'intérieur du cadre. */
export const SHEET_SIZE = 500;
export const SHEET = { left: 192, top: 413 };
/** La feuille, dans l'écran : d'où part le portrait du compte jumelé. */
export const SHEET_ON_STAGE = { x: 1920 - WIDTH + SHEET.left, y: SHEET.top - 2, width: SHEET_SIZE, height: SHEET_SIZE };

const PANEL = springOf(TV_MOTION.spring.panel);
/** La tête dépasse un peu sa place avant de s'y poser. */
const POP = springOf(TV_MOTION.spring.pop);

export const MascotScreen = memo(function MascotScreen({ sad = false, glad = false, wake, children }: {
  sad?: boolean;
  glad?: boolean;
  /** Ce qu'elle tient : quand il change, elle le regarde de nouveau. */
  wake: string;
  children?: ReactNode;
}) {
  // Sous l'ouverture de l'app, elle est déjà en place.
  const covered = useStill();
  const still = useCalm() || !MOTION_ENABLED || !RENDER.travel || covered;
  const risen = useSharedValue(still ? 1 : 0);
  const peeked = useSharedValue(still ? 1 : 0);
  useLayoutEffect(() => {
    if (still) return;
    risen.value = withSpring(1, PANEL);
    peeked.value = withDelay(70, withSpring(1, POP));
    // Une seule arrivée : au montage.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);
  const gaze = useMascotGaze(wake, glad);
  const rise = useAnimatedStyle(() => ({ transform: [{ translateY: RISE * (1 - risen.value) }] }));
  const peek = useAnimatedStyle(() => ({ transform: [{ translateY: HEAD_RISE * (1 - peeked.value) }] }));
  return (
    <Animated.View pointerEvents="none" style={[styles.mascot, rise]}>
      <View style={styles.body}><SvgXml xml={MASCOT_BODY} width={BODY.width} height={BODY.height} /></View>
      <View style={styles.sheet}>{children}</View>
      <View style={styles.neck}>
        <Animated.View style={peek}>
          <View style={styles.head}><SvgXml xml={sad ? MASCOT_HEAD_SAD : MASCOT_HEAD} width={HEAD.width} height={HEAD.height} /></View>
          <Eyes gaze={gaze} />
        </Animated.View>
      </View>
    </Animated.View>
  );
});

/** Les deux yeux, dans un cadre centré sur l'axe des paupières. */
const [LEFT, RIGHT] = MASCOT_EYES;
const EYES = { x: LEFT.white.x - LEFT.white.r, y: LEFT.white.y - LEFT.white.r, right: RIGHT.white.x + RIGHT.white.r, height: 2 * LEFT.white.r };

function Eyes({ gaze }: { gaze: MascotGaze }) {
  const blink = useAnimatedStyle(() => ({ transform: [{ scaleY: gaze.lid.value }] }));
  const left = usePupil(gaze, { x: -8, y: -1 }, { x: -1, y: 3 }, UNIT);
  const right = usePupil(gaze, { x: -3, y: -1 }, { x: 1, y: 3 }, UNIT);
  return (
    <Animated.View style={[styles.eyes, blink]}>
      {MASCOT_EYES.map((eye, at) => (
        <View key={eye.x} style={StyleSheet.absoluteFill}>
          <Dot {...eye.white} color="#fff" />
          <Animated.View style={[StyleSheet.absoluteFill, at === 0 ? left : right]}>
            <Dot x={eye.x} y={eye.y} r={eye.r} color={MASCOT_INK} />
            <Dot {...eye.glint} color="#fff" />
          </Animated.View>
        </View>
      ))}
    </Animated.View>
  );
}

function Dot({ x, y, r, color }: { x: number; y: number; r: number; color: string }) {
  const size = 2 * r * UNIT;
  return <View style={{ position: "absolute", left: (x - r - EYES.x) * UNIT, top: (y - r - EYES.y) * UNIT, width: size, height: size, borderRadius: size / 2, borderCurve: "circular", backgroundColor: color }} />;
}

const place = (box: { x: number; y: number; width: number; height: number }) => ({ left: box.x * UNIT, top: box.y * UNIT, width: box.width * UNIT, height: box.height * UNIT });
const BODY = place(MASCOT_BODY_BOX);
const HEAD = place(MASCOT_HEAD_BOX);

const styles = StyleSheet.create({
  mascot: { position: "absolute", right: 0, top: -2, width: WIDTH, height: HEIGHT },
  body: { position: "absolute", ...BODY },
  sheet: { position: "absolute", ...SHEET, width: SHEET_SIZE, height: SHEET_SIZE },
  // La tête sort de derrière l'écran : rien ne s'en voit sous son bord.
  neck: { position: "absolute", left: HEAD.left, top: 0, width: HEAD.width, height: MASCOT_HEAD_CLIP * UNIT, overflow: "hidden" },
  head: { position: "absolute", left: 0, top: HEAD.top },
  eyes: { position: "absolute", left: EYES.x * UNIT - HEAD.left, top: EYES.y * UNIT, width: (EYES.right - EYES.x) * UNIT, height: EYES.height * UNIT },
});
