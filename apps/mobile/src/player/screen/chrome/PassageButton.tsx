import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { Image } from "expo-image";
import { useTranslation } from "react-i18next";
import type { PlaybackOverlayGesture } from "@tentacle-tv/core/generated/PlaybackOverlayGesture";
import type { PlaybackWatchEpisode } from "@tentacle-tv/core/generated/PlaybackWatchEpisode";
import type { PlayerOverlay } from "@tentacle-tv/core/generated/PlayerOverlay";
import { Button, Icon, Press, RoundButton, Txt } from "@/kit";
import { GRAPHITE_CARD, GRAPHITE_FILL } from "../screenTokens";

interface Props {
  overlay: PlayerOverlay;
  next: PlaybackWatchEpisode | null;
  /** Peu de hauteur (téléphone couché, commandes à l'écran) : la carte de la suite se réduit à son bouton. */
  tight: boolean;
  onGesture: (gesture: PlaybackOverlayGesture) => void;
}

/** Le nom d'un passage quand le film le passera de lui-même : « Passer l'intro dans 5 s ». */
const COUNTED: Readonly<Record<string, string>> = {
  skipIntro: "skipIntroIn", skipRecap: "skipRecapIn", skipPreview: "skipPreviewIn", skipCredits: "skipCreditsIn",
  skipToPostCredits: "skipToPostCreditsIn", endPlayback: "endPlaybackIn", goToNextEpisode: "autoplayCountdown",
};

/**
 * Ce que le moteur propose au-dessus de la barre : passer un passage, aller à la suite, ou la carte de la suite pendant le
 * générique. Un seul à la fois ; la croix le refuse, et le décompte avec lui.
 */
export const PassageButton = memo(function PassageButton({ overlay, next, tight, onGesture }: Props) {
  const { t } = useTranslation("player");
  if (overlay.kind === "skip") {
    const { labelKey, countdownSeconds, dismissible } = overlay;
    const counted = countdownSeconds !== null ? COUNTED[labelKey] : undefined;
    return (
      <Pair onRefuse={dismissible ? () => onGesture({ kind: "dismiss" }) : undefined}>
        <Button kind="white" size="small" icon="skip_forward-fill" onPress={() => onGesture({ kind: "skipNow" })}>
          {counted ? t(counted, { seconds: countdownSeconds }) : t(labelKey)}
        </Button>
      </Pair>
    );
  }
  if (overlay.kind === "nextButton") {
    return (
      <Pair onRefuse={overlay.dismissible ? () => onGesture({ kind: "dismiss" }) : undefined}>
        <Button kind="white" size="small" icon="skip_forward-fill" onPress={() => onGesture({ kind: "playNow" })}>{t("nextEpisodeLabel")}</Button>
      </Pair>
    );
  }
  if (overlay.kind !== "nextCard" || overlay.final || !next) return null;
  const { countdownSeconds } = overlay;
  if (tight) {
    return (
      <Pair onRefuse={() => onGesture({ kind: "dismiss" })}>
        <Button kind="white" size="small" icon="skip_forward-fill" onPress={() => onGesture({ kind: "playNow" })}>
          {countdownSeconds !== null ? t("autoplayCountdown", { seconds: countdownSeconds }) : t("nextEpisodeLabel")}
        </Button>
      </Pair>
    );
  }
  return <NextCard next={next} countdown={countdownSeconds} onPlay={() => onGesture({ kind: "playNow" })} onRefuse={() => onGesture({ kind: "dismiss" })} />;
});

function Pair({ onRefuse, children }: { onRefuse?: () => void; children: React.ReactNode }) {
  const { t } = useTranslation("player");
  return (
    <View style={st.pair}>
      {onRefuse ? <RoundButton icon="x-bold" label={t("dismiss")} kind="quiet" size={36} onPress={onRefuse} style={st.refuse} /> : null}
      {children}
    </View>
  );
}

/** « À suivre » pendant le générique : le film reste visible, la carte tient dans un coin. */
function NextCard({ next, countdown, onPlay, onRefuse }: { next: PlaybackWatchEpisode; countdown: number | null; onPlay: () => void; onRefuse: () => void }) {
  const { t } = useTranslation("player");
  const when = countdown !== null ? t("mobile.nextIn", { seconds: countdown }) : t("upNext");
  return (
    <View style={st.card}>
      <Press label={`${when}, ${next.title}`} onPress={onPlay} scale={0.98} style={st.next}>
        <View style={st.picture}>
          {next.imageUrl ? <Image source={next.imageUrl} style={StyleSheet.absoluteFill} contentFit="cover" transition={180} accessible={false} /> : null}
          <View style={st.play}><Icon name="play-fill" size={15} color="#141018" /></View>
        </View>
        <View style={st.words}>
          <Txt kind="cardNote" num color="rgba(255, 255, 255, 0.75)" lines={1}>{when}</Txt>
          <Txt kind="card" color="#ffffff" lines={2}>{next.title}</Txt>
        </View>
      </Press>
      <RoundButton icon="x-bold" label={t("dismiss")} kind="quiet" size={44} onPress={onRefuse} />
    </View>
  );
}

const st = StyleSheet.create({
  pair: { flexDirection: "row", alignItems: "center", gap: 8 },
  refuse: { backgroundColor: GRAPHITE_FILL },
  card: { flexDirection: "row", alignItems: "center", maxWidth: 350, borderRadius: 20, backgroundColor: GRAPHITE_CARD, paddingRight: 4 },
  next: { flexDirection: "row", alignItems: "center", gap: 12, padding: 10, paddingRight: 4, flexShrink: 1 },
  picture: { width: 112, aspectRatio: 16 / 9, borderRadius: 12, overflow: "hidden", backgroundColor: "#28282a", alignItems: "center", justifyContent: "center" },
  play: { width: 34, height: 34, borderRadius: 17, backgroundColor: "#ffffff", alignItems: "center", justifyContent: "center", paddingLeft: 2 },
  words: { flexShrink: 1, gap: 2 },
});
