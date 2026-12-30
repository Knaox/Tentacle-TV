import { memo, useEffect, useMemo, type ReactNode } from "react";
import { StyleSheet, Text, View, type StyleProp, type ViewStyle } from "react-native";
import Animated, { useAnimatedStyle, useReducedMotion, useSharedValue, withDelay, withSpring } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { TV_MOTION } from "@tentacle-tv/theme";
import { KeyHint } from "../controls/KeyHint";
import { MOTION_ENABLED, springOf } from "../motion/motion";
import { FlapSynopsis } from "../openRow/FlapSynopsis";
import { useRemoteHints } from "../remote/remoteHints";
import { useSkin } from "../skin/SkinProvider";
import { DisplayTitle } from "../text/DisplayTitle";
import { fonts } from "../theme/tokens";
import type { HeroModel, HeroPress } from "./heroTypes";
import { hintParts } from "./hintParts";
import { MetaLine } from "./MetaLine";
import { SCENE, sceneTitleSize } from "./sceneLayout";
import { SCENE_RISE } from "./sceneMotion";

/**
 * Ce que la SCÈNE écrit (artefact « Mue TV », `told`) : la raison dans la
 * couleur vive, le titre géant condensé — jamais son logo —, la ligne d'infos,
 * deux lignes de résumé, ce que font OK et OK maintenu. Rien d'autre.
 *
 * Le texte change d'un coup avec le titre ; sur Apple TV, ses morceaux montent
 * l'un après l'autre (`SCENE_RISE`) pendant que l'image et la couleur fondent.
 */
const OK_LABEL: Record<HeroPress, string> = { play: "sceneResume", detail: "sceneDetails", request: "sceneRequest" };

export const SceneText = memo(function SceneText({ hero }: { hero: HeroModel }) {
  const { t } = useTranslation("cards");
  const { ink2, key } = useSkin();
  const remote = useRemoteHints();
  const hints = useMemo(() => [{ key: "OK", label: t(OK_LABEL[hero.press]) }, hintParts(t(remote.holdForOptions))], [t, hero.press, remote]);
  const { reason, title, meta, synopsis } = hero;
  const lead = reason ? 1 : 0;
  return (
    <View key={hero.id} style={styles.text}>
      {reason ? <Rising order={0} style={styles.lead}><Text style={[styles.reason, { color: key }]} numberOfLines={1}>{reason}</Text></Rising> : null}
      <Rising order={lead}><DisplayTitle width={SCENE.textWidth} max={sceneTitleSize(title)} lines={1}>{title}</DisplayTitle></Rising>
      {meta.length > 0 ? <Rising order={lead + 1} style={styles.meta}><MetaLine items={meta} singleLine /></Rising> : null}
      {synopsis ? <Rising order={lead + 2}><FlapSynopsis synopsis={synopsis} lines={2} width={SCENE.synopsisWidth} style={{ ...styles.synopsis, color: ink2 }} /></Rising> : null}
      <Rising order={lead + 3} style={styles.hint}><KeyHint hints={hints} /></Rising>
    </View>
  );
});

const SPRING = springOf(TV_MOTION.spring.scroll);

/** Un morceau du texte, qui monte à son tour quand le titre arrive ; posé d'emblée là où rien ne monte. */
function Rising({ order, style, children }: { order: number; style?: StyleProp<ViewStyle>; children: ReactNode }) {
  const reduced = useReducedMotion();
  const rises = SCENE_RISE !== null && MOTION_ENABLED && !reduced;
  const progress = useSharedValue(rises ? 0 : 1);
  useEffect(() => {
    if (rises && SCENE_RISE) progress.value = withDelay(order * SCENE_RISE.step, withSpring(1, SPRING));
    // Une fois, à son montage : le texte se remonte avec chaque titre.
  }, [rises, order, progress]);
  const rise = useAnimatedStyle(() => ({ opacity: Math.min(1, progress.value), transform: [{ translateY: (SCENE_RISE?.dy ?? 0) * (1 - progress.value) }] }));
  return rises ? <Animated.View style={[style, rise]}>{children}</Animated.View> : <View style={style}>{children}</View>;
}

const styles = StyleSheet.create({
  text: { width: SCENE.textWidth, alignItems: "flex-start" },
  lead: { marginBottom: 14 },
  reason: { ...fonts.bold, fontSize: 30, lineHeight: 43 },
  meta: { marginTop: 26, marginBottom: 12, alignSelf: "stretch" },
  synopsis: { fontSize: 28, lineHeight: 40 },
  hint: { marginTop: 22 },
});
