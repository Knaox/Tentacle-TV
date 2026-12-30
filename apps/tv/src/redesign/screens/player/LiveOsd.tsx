import { memo } from "react";
import { StyleSheet } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { PLAYER_BAR_KEY } from "@tentacle-tv/tv-core";
import { FocusGroup } from "../../focus/FocusGroup";
import { FocusTarget } from "../../focus/FocusTarget";
import { OsdControls, type OsdControlsProps } from "./OsdControls";
import { OSD_PLACES, remainingFrom } from "./OsdStill";
import { OsdClocks, OsdTimeline } from "./OsdTimeline";
import { OsdTitle } from "./OsdTitle";
import { BAR_ROW, CLOCK_ROW, PLAYER_EDGE, TIMELINE_TOP, TIMELINE_WIDTH } from "./playerLayout";
import { useChromeMotion, useChromeRow } from "./playerMotion";
import type { PlayerMedia, PlayerTimeline } from "./playerTypes";

/**
 * L'habillage vivant : le titre et l'heure de fin, la barre, les durées, les
 * commandes. Toujours monté — caché, il n'est pas dessiné, et tvOS ne le
 * focalise pas.
 *
 * Clés : celles d'`OsdControls`, et la BARRE (`PLAYER_BAR_KEY`,
 * `player:scrub`) : focalisée, ←/→ y avancent et reculent, OK ouvre l'avance
 * (tv-core `scrubController`). Groupes : `player:osd` — tout l'habillage, là
 * où l'intégration pose sa mémoire du dernier bouton ; `player:bar-bridge` —
 * une bande vide sous la barre, d'où BAS rend la dernière commande visitée.
 */

export interface LiveOsdProps extends Omit<OsdControlsProps, "inert"> {
  media: PlayerMedia;
  timeline: PlayerTimeline;
  /** À l'écran, et maître de la télécommande. */
  shown: boolean;
  /** Sa copie inerte est dessous : il paraît et s'efface sur place. */
  relayed: boolean;
  /** OK sur la barre : l'avance s'ouvre, sans bouger. */
  onScrub?: () => void;
}

export const LiveOsd = memo(function LiveOsd({ media, timeline, shown, relayed, onScrub, ...controls }: LiveOsdProps) {
  const motion = useChromeMotion(shown, relayed);
  const { fade } = motion;
  // Là, ou pas : à mi-course, ce sont ses morceaux qui sont à demi transparents.
  const present = useAnimatedStyle(() => ({ opacity: fade.value > 0.001 ? 1 : 0 }));
  const title = useChromeRow(motion, 0);
  const bar = useChromeRow(motion, 1);
  const clocks = useChromeRow(motion, 2);
  const row = useChromeRow(motion, 3);
  return (
    <Animated.View style={[StyleSheet.absoluteFill, present]} pointerEvents={shown ? "box-none" : "none"}>
      <FocusGroup focusKey="player:osd" style={StyleSheet.absoluteFill} pointerEvents="box-none">
        <Animated.View needsOffscreenAlphaCompositing={false} style={[OSD_PLACES.title, title]} pointerEvents="none">
          <OsdTitle media={media} remaining={remainingFrom(timeline.position, timeline.duration)} shown={shown} />
        </Animated.View>
        <Animated.View needsOffscreenAlphaCompositing={false} style={[OSD_PLACES.bar, bar]} pointerEvents="box-none">
          <FocusTarget focusKey={PLAYER_BAR_KEY} onPress={onScrub} accessibilityLabel={controls.labels.bar}>
            {(focused) => <OsdTimeline {...timeline} focused={focused} />}
          </FocusTarget>
        </Animated.View>
        <Animated.View needsOffscreenAlphaCompositing={false} style={[OSD_PLACES.clocks, clocks]} pointerEvents="none">
          <OsdClocks position={timeline.position} duration={timeline.duration} />
        </Animated.View>
        <FocusGroup focusKey="player:bar-bridge" style={styles.bridge} pointerEvents="none" />
        <Animated.View needsOffscreenAlphaCompositing={false} style={[OSD_PLACES.controls, row]} pointerEvents="box-none">
          <OsdControls {...controls} />
        </Animated.View>
      </FocusGroup>
    </Animated.View>
  );
});

const styles = StyleSheet.create({
  bridge: { position: "absolute", left: PLAYER_EDGE, top: TIMELINE_TOP + BAR_ROW + 4, width: TIMELINE_WIDTH, height: CLOCK_ROW },
});
