import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { SoftGradient, STAGE_SIZE } from "../../background/SoftGradient";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { FocusTarget } from "../../focus/FocusTarget";
import { usePresence } from "../../motion/useMotion";
import { SWAP_FLOOR } from "../../motion/useSwap";
import { useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { scrim, text } from "../../theme/tokens";
import { OsdTimeline, TIMELINE_ROW, TIMELINE_WIDTH } from "../player/OsdTimeline";
import { TRAILER_QUALITY_KEY, TRAILER_SUBTITLES_KEY, TRAILER_TIMELINE_KEY } from "@tentacle-tv/tv-core";
import type { TrailerTimeline, TrailerTools } from "./trailerTypes";

/**
 * Le bas de la bande-annonce, dans le graphite du lecteur : le titre à
 * gauche, [Sous-titres] [Qualité] à droite, AU-DESSUS de la barre ; la barre
 * de temps tout en bas (`OsdTimeline` du grand lecteur : écoulé, chargé,
 * restant qui décompte).
 *
 * La barre est une CIBLE (`trailer:timeline`) : focalisée, ←/→ avancent et
 * reculent (règles de tv-core, posées par l'adaptateur) ; au focus, elle
 * s'épaissit et sa tête grossit (`OsdTimeline focused`), dans la même rangée. `scrubTarget` : la
 * position visée d'un défilement, le trait rose de la frise ; pendant un
 * défilement, la barre reste SEULE (`trailerChromeShown`, tv-core).
 *
 * Les pilules sont du VERRE : montées à la demande, jamais masquées par
 * l'opacité — estompé, le chrome les laisse partir en fondu puis les démonte.
 * La barre (de simples vues) reste montée en lecture, à l'opacité plancher
 * (`SWAP_FLOOR` : tvOS tiendrait pour caché le focus qu'elle garde). Rien ne
 * dessine PAR-DESSUS une cible : le voile et le titre sont posés avant elles.
 *
 * Deux bandes vides, des ponts que l'intégration arme selon le focus (rien
 * ne s'y voit) : `trailer:bridge-timeline`, entre les pilules et la barre
 * (HAUT depuis la barre → le dernier bouton visité), et
 * `trailer:bridge-tools`, au-dessus des pilules (HAUT depuis un bouton → la
 * croix).
 */

export interface TrailerChromeLabels {
  kicker: string;
  /** Le nom lu de la barre (accessibilité). */
  timeline: string;
  subtitles: string;
  quality: string;
}

const SAFE = TV_STAGE.safe;
/** Ce que les deux pilules laissent au titre. */
const TITLE_WIDTH = 1140;
const SCRIM_HEIGHT = 540;
/** Le voile du lecteur : le noir du graphite, du bas jusqu'à la mi-hauteur. */
const VEIL = [scrim(0), scrim(0.62), scrim(0.94)];
const VEIL_STOPS = [0, 0.55, 1];
/** Le haut de la rangée de la barre, tout en bas de la scène. */
const TIMELINE_TOP = STAGE_SIZE.height - SAFE.y - TIMELINE_ROW - 10;
/** L'écart entre la rangée du titre et des pilules et la barre. */
const ROW_GAP = 34;
/** Le pont tient dans cet écart sans toucher les pilules ni la barre. */
const BRIDGE_INSET = { top: 6, bottom: 24 };

export const TrailerChrome = memo(function TrailerChrome({
  title,
  labels,
  timeline,
  tools,
  lit,
  timelineLit,
  controlsShown,
  scrubTarget,
  onOpenSubtitles,
  onOpenQuality,
  onPressTimeline,
}: {
  title: string;
  labels: TrailerChromeLabels;
  timeline: TrailerTimeline;
  tools: TrailerTools;
  /** 0 → 1 : le chrome allumé (titre, pilules). */
  lit: SharedValue<number>;
  /** 0 → 1 : la barre et son voile — seuls à l'écran pendant un défilement. */
  timelineLit: SharedValue<number>;
  /** Les pilules à l'écran : le chrome allumé, aucun panneau ouvert. */
  controlsShown: boolean;
  scrubTarget?: number | null;
  onOpenSubtitles?: () => void;
  onOpenQuality?: () => void;
  /** OK sur la barre : montrer le chrome, puis la pause (« OK puis OK »). */
  onPressTimeline?: () => void;
}) {
  const { ink2 } = useSkin();
  const faded = useAnimatedStyle(() => ({ opacity: lit.value }));
  const veil = useAnimatedStyle(() => ({ opacity: timelineLit.value }));
  const floored = useAnimatedStyle(() => ({ opacity: Math.max(SWAP_FLOOR, timelineLit.value) }));
  return (
    <View style={StyleSheet.absoluteFill} pointerEvents="box-none">
      <Animated.View pointerEvents="none" style={[styles.scrim, veil]}>
        <SoftGradient width={STAGE_SIZE.width} height={SCRIM_HEIGHT} colors={VEIL} locations={VEIL_STOPS} />
      </Animated.View>
      <View style={styles.row} pointerEvents="box-none">
        <Animated.View pointerEvents="none" style={[styles.caption, faded]}>
          <Text style={[text.small, { color: ink2 }]}>{labels.kicker}</Text>
          <DisplayTitle width={TITLE_WIDTH} max={62} style={styles.title}>{title}</DisplayTitle>
        </Animated.View>
        <Tools tools={tools} labels={labels} shown={controlsShown} onOpenSubtitles={onOpenSubtitles} onOpenQuality={onOpenQuality} />
      </View>
      <FocusGroup focusKey="trailer:bridge-timeline" style={styles.bridge} pointerEvents="none" />
      <Animated.View style={[styles.timeline, floored]} pointerEvents="box-none">
        <FocusTarget focusKey={TRAILER_TIMELINE_KEY} onPress={onPressTimeline} accessibilityLabel={labels.timeline}>
          {(focused) => (
            <OsdTimeline position={timeline.position} duration={timeline.duration} buffered={timeline.buffered} ghost={scrubTarget ?? null} focused={focused} />
          )}
        </FocusTarget>
      </Animated.View>
    </View>
  );
});

function Tools({ tools, labels, shown, onOpenSubtitles, onOpenQuality }: {
  tools: TrailerTools;
  labels: TrailerChromeLabels;
  shown: boolean;
  onOpenSubtitles?: () => void;
  onOpenQuality?: () => void;
}) {
  const any = tools.subtitles || tools.quality;
  const presence = usePresence(shown && any, "chrome");
  const appear = useAnimatedStyle(() => ({ opacity: presence.progress.value }));
  if (!presence.mounted) return null;
  return (
    <View style={styles.tools}>
      <FocusGroup focusKey="trailer:bridge-tools" style={styles.toolsBridge} pointerEvents="none" />
      <Animated.View style={[styles.toolsRow, appear]}>
        {tools.subtitles ? (
          <PillButton variant="glass" icon="subtitles" label={labels.subtitles} focusKey={TRAILER_SUBTITLES_KEY} onPress={onOpenSubtitles} />
        ) : null}
        {tools.quality ? (
          <PillButton variant="glass" icon="gauge" label={labels.quality} focusKey={TRAILER_QUALITY_KEY} onPress={onOpenQuality} />
        ) : null}
      </Animated.View>
    </View>
  );
}

const styles = StyleSheet.create({
  scrim: { position: "absolute", left: 0, right: 0, top: STAGE_SIZE.height - SCRIM_HEIGHT, height: SCRIM_HEIGHT },
  // Le titre et les pilules, alignés sur leur bas, juste au-dessus de la barre.
  row: {
    position: "absolute",
    left: SAFE.x,
    right: SAFE.x,
    bottom: STAGE_SIZE.height - TIMELINE_TOP + ROW_GAP,
    flexDirection: "row",
    alignItems: "flex-end",
    gap: 48,
  },
  caption: { flex: 1 },
  title: { marginTop: 8 },
  tools: { flexShrink: 0 },
  // Au-dessus des pilules, de leur largeur, sans les toucher (leur soulèvement au focus compris).
  toolsBridge: { position: "absolute", left: 0, right: 0, bottom: "100%", marginBottom: 18, height: 12 },
  toolsRow: { flexDirection: "row", alignItems: "center", gap: 14 },
  timeline: { position: "absolute", left: SAFE.x, top: TIMELINE_TOP, width: TIMELINE_WIDTH },
  // Entre le bas des pilules et la barre : ne chevauche aucune cible.
  bridge: {
    position: "absolute",
    left: SAFE.x,
    width: TIMELINE_WIDTH,
    top: TIMELINE_TOP - ROW_GAP + BRIDGE_INSET.top,
    height: ROW_GAP - BRIDGE_INSET.bottom,
  },
});
