import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTranslation } from "react-i18next";
import type { SharedValue } from "react-native-reanimated";
import { Button, RoundButton, SkinFade, Title, Txt } from "@/kit";
import { TrailerScrub } from "./TrailerScrub";
import type { TrailerShowState } from "./useTrailerShow";

interface TrailerHudProps {
  show: TrailerShowState;
  /** La première image n'est pas encore venue : rien à mettre en pause. */
  waits: boolean;
  paused: boolean;
  muted: boolean;
  progress: SharedValue<number>;
  length: number;
  onClose: () => void;
  onPause: () => void;
  onMute: () => void;
  onSeek: (seconds: number) => void;
}

/** « Version française, saison 2, 1 sur 3 » : ce qu'on entend, ce que ça couvre, où on en est. */
function useCaption({ entry, play, language, index, count }: TrailerShowState): string {
  const { t } = useTranslation(["common", "titleMobile"]);
  const say = t as (key: string, values?: Record<string, unknown>) => string;
  const version = play?.version ?? entry?.version;
  const french = (language ?? "").toLowerCase().startsWith("fr");
  const spoken = !version || version === "unknown" ? null : french ? { localized: "vf", subtitled: "vostfr", original: "vo" }[version] ?? null : version;
  return [
    spoken ? say(`common:trailerVersion_${spoken}`) : null,
    entry?.scope?.kind === "season" ? say("common:trailerScopeSeason", { season: entry.scope.season }) : null,
    entry ? say(`common:trailerOrigin_${entry.origin}`) : null,
    count > 1 ? say("titleMobile:rank", { index: index + 1, count }) : null,
  ].filter(Boolean).join(", ");
}

/** Les commandes d'une bande-annonce, sur l'image : fermer, ce qui se joue, le son, les sous-titres, avancer, la voisine. */
export const TrailerHud = memo(function TrailerHud({ show, waits, paused, muted, progress, length, onClose, onPause, onMute, onSeek }: TrailerHudProps) {
  const { t } = useTranslation(["titleMobile", "common"]);
  const insets = useSafeAreaInsets();
  const side = { paddingLeft: insets.left + 16, paddingRight: insets.right + 16 };
  const caption = useCaption(show);
  return (
    <View pointerEvents="box-none" style={StyleSheet.absoluteFill}>
      <SkinFade role="stage" at={[0, 1]} alphas={[0.62, 0]} style={[st.veilTop, { height: insets.top + 110 }]} />
      <SkinFade role="stage" at={[0, 1]} alphas={[0, 0.62]} style={[st.veilFoot, { height: insets.bottom + 150 }]} />
      <View pointerEvents="box-none" style={[st.top, side, { paddingTop: insets.top + 8 }]}>
        <RoundButton kind="quiet" size={44} icon="x-bold" label={t("common:trailerClose")} onPress={onClose} />
        <View style={st.words} pointerEvents="none">
          <Title size="item" lines={1}>{show.entry?.name || t("trailer")}</Title>
          {caption ? <Txt kind="note" tone="ink2" lines={1}>{caption}</Txt> : null}
        </View>
        {show.toggleSubtitle ? (
          <RoundButton
            kind={show.subtitle ? "plain" : "quiet"} size={44} icon="subtitles-regular"
            label={t("common:trailerSubtitles")} hint={show.subtitle ? undefined : t("common:trailerSubtitlesOff")} onPress={show.toggleSubtitle}
          />
        ) : null}
        <RoundButton kind="quiet" size={44} icon={muted ? "speaker_x-fill" : "speaker_high-regular"} label={t(muted ? "soundOn" : "soundOff")} onPress={onMute} />
      </View>
      {waits ? null : (
        <View pointerEvents="box-none" style={st.middle}>
          <RoundButton kind="glass" size={72} icon={paused ? "play-fill" : "pause-fill"} label={t(paused ? "play" : "pause")} onPress={onPause} />
        </View>
      )}
      <View pointerEvents="box-none" style={[st.foot, side, { paddingBottom: insets.bottom + 14 }]}>
        <TrailerScrub progress={progress} length={length} onSeek={onSeek} />
        {show.count > 1 ? (
          <View style={st.pair}>
            <Button kind="quiet" size="small" icon="skip_back-fill" disabled={!show.previous} label={t("common:trailerPrevious")} onPress={show.previous ?? undefined}>{t("previous")}</Button>
            <Button kind="quiet" size="small" icon="skip_forward-fill" disabled={!show.next} label={t("common:trailerNext")} onPress={show.next ?? undefined}>{t("next")}</Button>
          </View>
        ) : null}
      </View>
    </View>
  );
});

const st = StyleSheet.create({
  veilTop: { position: "absolute", left: 0, right: 0, top: 0 },
  veilFoot: { position: "absolute", left: 0, right: 0, bottom: 0 },
  top: { flexDirection: "row", alignItems: "center", gap: 10 },
  words: { flex: 1, minWidth: 0 },
  middle: { ...StyleSheet.absoluteFillObject, alignItems: "center", justifyContent: "center" },
  foot: { position: "absolute", left: 0, right: 0, bottom: 0, gap: 6 },
  pair: { flexDirection: "row", justifyContent: "space-between", marginHorizontal: -8 },
});
