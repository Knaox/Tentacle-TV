import { memo } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import { useTranslation } from "react-i18next";
import { Icon, Press, Spinner, type IconName } from "@/kit";
import { haptic } from "@/utils/haptics";
import { GRAPHITE_FILL, type PlayerLayout } from "../screenTokens";
import { STEP } from "../steps";

interface Props {
  layout: PlayerLayout;
  paused: boolean;
  /** Le film attend des images : la roue prend la place du signe, le bouton reste utilisable. */
  waiting: boolean;
  onPlayPause: () => void;
  onSeekBy: (delta: number) => void;
  /** Absents : aucun voisin, ou pas la place (téléphone debout). */
  onPrevious?: () => void;
  onNext?: () => void;
  episodes: boolean;
}

/** Le milieu : reculer, lire, avancer ; les épisodes voisins quand l'écran est assez large. */
export const Transport = memo(function Transport({ layout, paused, waiting, onPlayPause, onSeekBy, onPrevious, onNext, episodes }: Props) {
  const { t } = useTranslation("player");
  const { round, play, gap, pad, land } = layout;
  const neighbours = episodes && (land || pad);
  const icon = Math.round(round * 0.42);
  return (
    <View pointerEvents="box-none" style={[StyleSheet.absoluteFill, st.middle, { gap }]}>
      {neighbours ? <Control name="skip_back-fill" label={t("previousEpisodeLabel")} size={round} icon={icon} disabled={!onPrevious} onPress={onPrevious} /> : null}
      <Control name="seek_back-glyph" label={t("seekBackBy", { seconds: STEP.back })} size={round} icon={icon + 4} onPress={() => onSeekBy(-STEP.back)} />
      <Control
        name={paused ? "play-fill" : "pause-fill"} label={t(paused ? "play" : "pause")} size={play} icon={Math.round(play * 0.42)} waiting={waiting}
        onPress={() => { haptic("tap"); onPlayPause(); }} style={st.filled}
      />
      <Control name="seek_forward-glyph" label={t("seekForwardBy", { seconds: STEP.forward })} size={round} icon={icon + 4} onPress={() => onSeekBy(STEP.forward)} />
      {neighbours ? <Control name="skip_forward-fill" label={t("nextEpisodeLabel")} size={round} icon={icon} disabled={!onNext} onPress={onNext} /> : null}
    </View>
  );
});

function Control({ name, label, size, icon, waiting, disabled, onPress, style }: {
  name: IconName; label: string; size: number; icon: number; waiting?: boolean; disabled?: boolean; onPress?: () => void; style?: StyleProp<ViewStyle>;
}) {
  return (
    <Press label={label} disabled={disabled} scale={0.92} onPress={onPress} style={[st.round, { width: size, height: size, borderRadius: size / 2 }, style]}>
      {waiting ? <Spinner size={icon} color="#ffffff" /> : <Icon name={name} size={icon} color="#ffffff" />}
    </Press>
  );
}

const st = StyleSheet.create({
  middle: { flexDirection: "row", alignItems: "center", justifyContent: "center" },
  round: { alignItems: "center", justifyContent: "center" },
  filled: { backgroundColor: GRAPHITE_FILL },
});
