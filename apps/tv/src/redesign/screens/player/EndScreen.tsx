import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { TV_STAGE } from "@tentacle-tv/theme";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { FocusTarget } from "../../focus/FocusTarget";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { pressScale, usePressProgress } from "../../motion/pressProgress";
import { Rise, RiseGroup } from "../../motion/rise";
import { RatingStars } from "../../rating/RatingStars";
import { focusScale } from "../../render/focusScale";
import { SceneArt } from "../../scene/SceneArt";
import { alpha, FOCUS_INK, FOCUS_WHITE } from "../../skin/skin";
import { SkinProvider, useSkin } from "../../skin/SkinProvider";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { ACTIONS_GAP, PLAYER_EDGE } from "./playerLayout";
import type { EndScreenModel, PlayerLabels } from "./playerTypes";

/**
 * La VRAIE fin d'un épisode, plein écran : ce n'est plus le lecteur, c'est
 * déjà la suite. L'image de l'épisode suivant aux couleurs de sa série, son
 * titre en très grand, le début de son résumé, « Lire maintenant dans 8 s » et
 * « Retour à la fiche » ; dessous, la note de l'épisode qu'on vient de voir.
 *
 * Clés : `end:play`, `end:leave`, `end:rate` ; groupes `end:actions` et
 * `end:rating` (les deux étages : l'un sous l'autre, sans rien d'aligné), et
 * `end:screen` — l'écran entier, où l'intégration retient le focus.
 */

const TEXT_WIDTH = 1100;

export interface EndScreenProps {
  model: EndScreenModel;
  labels: Pick<PlayerLabels, "playNow" | "leaveEnd" | "rateEpisode" | "rate">;
  onPlayNext?: () => void;
  onLeave?: () => void;
  onRate?: () => void;
}

export const EndScreen = memo(function EndScreen(props: EndScreenProps) {
  return (
    <SkinProvider skin={props.model.skin}>
      <Scene {...props} />
    </SkinProvider>
  );
});

function Scene({ model, labels, onPlayNext, onLeave, onRate }: EndScreenProps) {
  const skin = useSkin();
  return (
    <View style={[StyleSheet.absoluteFill, { backgroundColor: skin.bg }]}>
      <FocusGroup focusKey="end:screen" style={StyleSheet.absoluteFill}>
        <SceneArt uri={model.imageUri} skin={model.skin} />
        <View style={styles.column} pointerEvents="box-none">
          <RiseGroup>
            <Rise index={0}><Text style={[styles.kicker, { color: skin.key }]} numberOfLines={1}>{model.kicker}</Text></Rise>
            <Rise index={1}><DisplayTitle width={TEXT_WIDTH}>{model.title}</DisplayTitle></Rise>
            {model.overview ? <Rise index={2}><Text style={[styles.overview, { color: skin.ink2 }]} numberOfLines={3}>{model.overview}</Text></Rise> : null}
            <Rise index={3}>
              <FocusGroup focusKey="end:actions" style={styles.actions}>
                <PillButton variant="brand" icon="play" label={model.countdownLabel ?? labels.playNow} focusKey="end:play" onPress={onPlayNext} />
                <PillButton label={labels.leaveEnd} focusKey="end:leave" onPress={onLeave} />
              </FocusGroup>
            </Rise>
            {model.rating !== undefined ? (
              <Rise index={4}>
                <FocusGroup focusKey="end:rating" style={styles.rating}>
                  <Text style={[styles.ask, { color: skin.ink2 }]} numberOfLines={1}>{labels.rateEpisode}</Text>
                  <FocusTarget focusKey="end:rate" onPress={onRate} accessibilityLabel={labels.rate}>
                    {(focused) => <Stars focused={focused} score={model.rating ?? 0} />}
                  </FocusTarget>
                </FocusGroup>
              </Rise>
            ) : null}
          </RiseGroup>
        </View>
      </FocusGroup>
    </View>
  );
}

const LIFT = focusScale(TV_STAGE.focus.buttonScale) - 1;

/** Le bouton de la note : cinq étoiles, celles qu'on a posées à la couleur vive. */
function Stars({ focused, score }: { focused: boolean; score: number }) {
  const skin = useSkin();
  const p = useFocusProgress(focused);
  const press = usePressProgress();
  const lift = useAnimatedStyle(() => ({ transform: [{ scale: (1 + LIFT * p.value) * pressScale(press ? press.value : 0) }] }));
  return (
    <Animated.View style={[styles.stars, { backgroundColor: focused ? FOCUS_WHITE : skin.fill2 }, lift]}>
      {/* Sur le blanc du focus, une étoile vide s'écrit à l'encre : à sa teinte de repos, elle disparaîtrait. */}
      <RatingStars score={score} size={55} gap={10} fill={skin.key} outline={focused ? alpha(FOCUS_INK, 0.16) : skin.fill2} />
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  column: { position: "absolute", left: PLAYER_EDGE, bottom: 84, width: TEXT_WIDTH },
  kicker: { ...fonts.text[650], fontSize: 30, lineHeight: 43, marginBottom: 14 },
  overview: { ...fonts.text[500], fontSize: 28, lineHeight: 40, marginTop: 26, maxWidth: 952 },
  actions: { flexDirection: "row", gap: ACTIONS_GAP, marginTop: 36 },
  rating: { flexDirection: "row", alignItems: "center", gap: 26, marginTop: 64 },
  ask: { ...fonts.text[500], fontSize: 28, lineHeight: 40 },
  stars: { height: 76, borderRadius: 38, paddingHorizontal: 34, justifyContent: "center" },
});
