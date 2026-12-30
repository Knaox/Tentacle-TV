import { memo, useEffect, useState } from "react";
import { AccessibilityInfo, StyleSheet, View } from "react-native";
import Animated, { cancelAnimation, Easing, useAnimatedStyle, useReducedMotion, useSharedValue, withTiming } from "react-native-reanimated";
import { STILL_WATCHING_TV_KEYS } from "@tentacle-tv/tv-core";
import { BrandGradient } from "../../brand/BrandGradient";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { white } from "../../theme/tokens";
import { CORNER_ACTIONS, CornerBox, CornerWords } from "./Corner";
import type { StillWatchingModel } from "./playerTypes";

/**
 * « Vous regardez encore ? » — dans le coin, À LA PLACE du bouton de saut et
 * de « À suivre ». Deux états : la question, son décompte et la barre au
 * dégradé qui se vide ; puis « Lecture en pause » et « Reprendre ».
 *
 * Clés : `stillwatching:continue`, `stillwatching:pause`,
 * `stillwatching:resume` (tv-core `STILL_WATCHING_TV_KEYS`) ; groupe
 * `stillwatching:actions`, qui retient le focus. Qui le prend, ce que font
 * les touches : l'intégration (tv-core `stillWatchingTv`).
 */

export const StillWatchingCard = memo(function StillWatchingCard({
  model,
  onContinue,
  onPause,
  onResume,
}: {
  model: StillWatchingModel;
  onContinue?: () => void;
  onPause?: () => void;
  onResume?: () => void;
}) {
  const asking = model.phase === "asking";
  // Le lecteur d'écran dit le changement d'état, une fois — le focus, lui, se pose sans voix.
  useEffect(() => { AccessibilityInfo.announceForAccessibility(model.title); }, [model.title]);

  return (
    <CornerBox>
      <CornerWords title={model.title} body={model.body} />
      {asking ? <CountdownBar remainingMs={model.remainingMs} totalMs={model.totalMs} /> : null}
      <FocusGroup focusKey="stillwatching:actions" style={styles.actions}>
        {asking ? (
          <>
            <PillButton variant="brand" icon="play" label={model.continueLabel} focusKey={STILL_WATCHING_TV_KEYS.continue} onPress={onContinue} />
            <PillButton variant="glass" label={model.pauseLabel} focusKey={STILL_WATCHING_TV_KEYS.pause} onPress={onPause} />
          </>
        ) : (
          <PillButton variant="brand" icon="play" label={model.resumeLabel} focusKey={STILL_WATCHING_TV_KEYS.resume} onPress={onResume} />
        )}
      </FocusGroup>
    </CornerBox>
  );
});

/**
 * La barre du décompte : le dégradé de marque qui se VIDE en `scaleX`, UNE
 * animation linéaire armée au montage sur le temps qui reste — jamais une
 * largeur recalculée à chaque battement. Elle part donc du vrai reste, et
 * touche zéro à l'instant de la pause. Sous « Réduire les animations », elle
 * se pose à chaque seconde, sans glisser.
 */
function CountdownBar({ remainingMs, totalMs }: { remainingMs: number; totalMs: number }) {
  const reduced = useReducedMotion();
  const left = totalMs > 0 ? Math.min(1, Math.max(0, remainingMs / totalMs)) : 0;
  const [armed] = useState(() => ({ fraction: left, durationMs: Math.max(0, remainingMs) }));
  const scale = useSharedValue(armed.fraction);
  useEffect(() => {
    if (reduced) return undefined;
    scale.value = withTiming(0, { duration: armed.durationMs, easing: Easing.linear });
    return () => cancelAnimation(scale);
  }, [armed, reduced, scale]);
  const fill = useAnimatedStyle(() => ({ transform: [{ scaleX: scale.value }] }));
  return (
    <View style={styles.track}>
      <Animated.View style={[styles.fill, reduced ? { transform: [{ scaleX: left }] } : fill]}>
        <BrandGradient />
      </Animated.View>
    </View>
  );
}

const styles = StyleSheet.create({
  track: { height: 6, marginTop: 22, borderRadius: 3, overflow: "hidden", backgroundColor: white(0.26) },
  // Seule la piste, de taille fixe, rogne : ce qui se vide change de taille à chaque image.
  fill: { ...StyleSheet.absoluteFillObject, transformOrigin: "left" },
  actions: { ...CORNER_ACTIONS, marginTop: 28 },
});
