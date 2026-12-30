import { memo } from "react";
import { Image, StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { ActivitySpinner } from "../../controls/ActivitySpinner";
import { BACK_TOP, BackButton } from "../../controls/BackButton";
import { PillButton } from "../../controls/PillButton";
import { ProgressBar } from "../../controls/ProgressBar";
import { FocusGroup } from "../../focus/FocusGroup";
import { Icon } from "../../icons/Icon";
import { Presented } from "../../motion/Presented";
import { DisplayTitle } from "../../text/DisplayTitle";
import { fonts } from "../../theme/tokens";
import { PLAYER_EDGE } from "./playerLayout";
import type { PlayerLabels, PlayerMedia, PlayerPhase } from "./playerTypes";
import { PLAYER, shade } from "./surfaces";

/**
 * L'ouverture d'un film — elle couvre tout, habillage compris, tant que la
 * première image n'est pas là. L'image de l'œuvre sous un voile ; en bas à
 * gauche, son titre en très grand, et ce qui se passe :
 * - résolution : le jalon PrismCore (« Indexation (premier visionnage)… ») et
 *   la part franchie — la seule attente longue, qui mérite d'être mesurée ;
 * - démarrage : « Préparation… » — ou pourquoi l'attente, quand un serveur
 *   transcode lentement, en fondu ;
 * - échec : le message et « Réessayer » ; un REFUS des droits de lecture du
 *   compte : un cadenas, la ligne d'aide, et Retour seul.
 *
 * Retour est toujours là : écrit sous le titre quand il est la seule chose à
 * faire ; à côté de « Réessayer », la croix en haut à gauche, comme partout.
 * Clés : `loading:back`, `loading:retry` ; groupe `loading:screen` — l'écran
 * entier, où l'intégration retient le focus.
 */

const TITLE_WIDTH = 1200;

/** La ligne d'une ouverture qui se fait attendre : jamais focalisable. */
function Hint({ text, appear }: { text: string; appear: SharedValue<number> }) {
  const fade = useAnimatedStyle(() => ({ opacity: appear.value }));
  return <Animated.Text style={[styles.say, fade]} numberOfLines={1}>{text}</Animated.Text>;
}

export const PlayerLoading = memo(function PlayerLoading({
  media,
  phase,
  labels,
  onBack,
  onRetry,
}: {
  media: PlayerMedia;
  phase: Exclude<PlayerPhase, { kind: "playing" }>;
  labels: Pick<PlayerLabels, "retry" | "back" | "opening">;
  onBack?: () => void;
  onRetry?: () => void;
}) {
  const failed = phase.kind === "failed";
  const refused = phase.kind === "failed" ? phase.refused ?? null : null;
  const step = phase.kind === "resolving" ? phase.step : null;
  const hint = phase.kind === "starting" ? phase.hint ?? null : null;
  const retry = failed && !refused;
  return (
    <FocusGroup focusKey="loading:screen" style={styles.root}>
      {media.backdropUri ? <Image source={{ uri: media.backdropUri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} /> : null}
      <View style={[StyleSheet.absoluteFill, styles.veil]} />
      {retry ? (
        <View style={styles.back}>
          <BackButton focusKey="loading:back" onPress={onBack} />
        </View>
      ) : null}
      <View style={styles.block}>
        {media.subtitle ? <Text style={styles.subtitle} numberOfLines={1}>{media.subtitle}</Text> : null}
        <DisplayTitle width={TITLE_WIDTH}>{media.title}</DisplayTitle>
        {failed ? (
          <View style={styles.failure}>
            <View style={styles.line}>
              <Icon name={refused ? "lock" : "alert"} size={44} color={PLAYER.ink} />
              <Text style={[styles.say, styles.message]}>{phase.message}</Text>
            </View>
            {refused ? <Text style={styles.help}>{refused.hint}</Text> : null}
          </View>
        ) : (
          <View style={styles.progress}>
            <View style={styles.line}>
              <View style={styles.spinner}>
                <ActivitySpinner size="large" color={PLAYER.ink} />
              </View>
              {hint ? null : <Text style={styles.say} numberOfLines={1}>{step?.label ?? labels.opening}</Text>}
              <Presented value={hint} motion="reveal">{(text, appear) => <Hint text={text} appear={appear} />}</Presented>
            </View>
            {step ? <ProgressBar value={(step.index + 1) / step.count} style={styles.steps} /> : null}
          </View>
        )}
        <View style={styles.actions}>
          {/* UN bouton, qui change de geste : à l'échec, « Retour » devient
              « Réessayer » sans perdre le focus qu'il tient. */}
          <PillButton
            icon={retry ? "refresh" : undefined}
            label={retry ? labels.retry : labels.back}
            focusKey={retry ? "loading:retry" : "loading:back"}
            onPress={retry ? onRetry : onBack}
          />
        </View>
      </View>
    </FocusGroup>
  );
});

const styles = StyleSheet.create({
  root: { ...StyleSheet.absoluteFillObject, backgroundColor: "#000" },
  veil: { backgroundColor: shade(0.72) },
  back: { position: "absolute", top: BACK_TOP, left: PLAYER_EDGE },
  block: { position: "absolute", left: PLAYER_EDGE, bottom: 96, width: TITLE_WIDTH },
  subtitle: { ...fonts.text[500], fontSize: 30, lineHeight: 42, marginBottom: 14, color: PLAYER.ink2 },
  progress: { marginTop: 44, gap: 24 },
  line: { flexDirection: "row", alignItems: "center", gap: 26 },
  spinner: { width: 64, height: 64, alignItems: "center", justifyContent: "center" },
  say: { ...fonts.text[500], fontSize: 30, lineHeight: 42, color: PLAYER.ink2 },
  steps: { width: 460 },
  failure: { marginTop: 44, gap: 12 },
  message: { flexShrink: 1, color: PLAYER.ink },
  help: { ...fonts.text[500], fontSize: 28, lineHeight: 40, marginLeft: 70, maxWidth: 900, color: PLAYER.ink2 },
  actions: { flexDirection: "row", marginTop: 50 },
});
