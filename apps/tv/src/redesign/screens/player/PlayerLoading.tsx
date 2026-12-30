import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { PillButton } from "../../controls/PillButton";
import { FocusGroup } from "../../focus/FocusGroup";
import { Icon } from "../../icons/Icon";
import { fonts } from "../../theme/tokens";
import { OPENING_TEXT, OpeningScreen, OpeningWait } from "./OpeningScreen";
import type { PlayerLabels, PlayerMedia, PlayerPhase } from "./playerTypes";
import { PLAYER } from "./surfaces";

/**
 * L'ouverture d'un film (`OpeningScreen`) — elle couvre tout, habillage
 * compris, tant que la première image n'est pas là : « Préparation… », le
 * jalon en cours (« Indexation (premier visionnage)… »), ou pourquoi l'attente
 * quand un serveur transcode lentement. Un échec : le message et
 * « Réessayer » ; un REFUS des droits de lecture du compte : un cadenas, la
 * ligne d'aide, et « Retour » seul.
 *
 * « Retour » est écrit sous le titre : seul tant que ça s'ouvre, à côté de
 * « Réessayer » après un échec. Clés : `loading:back`, `loading:retry` ;
 * groupe `loading:screen` — l'écran entier, où l'intégration retient le focus.
 */

type OpeningPhase = Exclude<PlayerPhase, { kind: "playing" }>;

function Status({ phase, opening }: { phase: OpeningPhase; opening: string }) {
  if (phase.kind !== "failed") {
    return phase.kind === "resolving"
      ? <OpeningWait text={phase.step?.label ?? opening} />
      : <OpeningWait text={opening} hint={phase.hint} />;
  }
  return (
    <View style={styles.failure}>
      <View style={OPENING_TEXT.line}>
        <Icon name={phase.refused ? "lock" : "alert"} size={44} color={PLAYER.ink} />
        <Text style={[OPENING_TEXT.say, styles.message]}>{phase.message}</Text>
      </View>
      {phase.refused ? <Text style={styles.help}>{phase.refused.hint}</Text> : null}
    </View>
  );
}

export const PlayerLoading = memo(function PlayerLoading({ media, phase, labels, onBack, onRetry }: {
  media: PlayerMedia;
  phase: OpeningPhase;
  labels: Pick<PlayerLabels, "retry" | "back" | "opening">;
  onBack?: () => void;
  onRetry?: () => void;
}) {
  const retry = phase.kind === "failed" && !phase.refused;
  return (
    <FocusGroup focusKey="loading:screen" style={StyleSheet.absoluteFill}>
      <OpeningScreen
        backdropUri={media.backdropUri}
        kicker={media.subtitle}
        title={media.title}
        actions={(
          <>
            {/* Le PREMIER bouton change de geste : à l'échec, « Retour » devient
                « Réessayer » sans perdre le focus qu'il tient. */}
            <PillButton
              icon={retry ? "refresh" : undefined}
              label={retry ? labels.retry : labels.back}
              focusKey={retry ? "loading:retry" : "loading:back"}
              onPress={retry ? onRetry : onBack}
            />
            {retry ? <PillButton label={labels.back} focusKey="loading:back" onPress={onBack} /> : null}
          </>
        )}
      >
        <Status phase={phase} opening={labels.opening} />
      </OpeningScreen>
    </FocusGroup>
  );
});

const styles = StyleSheet.create({
  failure: { gap: 12 },
  message: { flexShrink: 1, color: PLAYER.ink },
  help: { ...fonts.text[500], fontSize: 28, lineHeight: 40, marginLeft: 70, maxWidth: 900, color: PLAYER.ink2 },
});
