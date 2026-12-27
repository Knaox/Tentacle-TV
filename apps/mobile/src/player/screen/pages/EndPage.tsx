import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { PlaybackWatchEpisode } from "@tentacle-tv/core/generated/PlaybackWatchEpisode";
import type { PlaybackWatchItem } from "@tentacle-tv/core/generated/PlaybackWatchItem";
import { Button, GiantTitle, Icon, Picture, Press, RateStars, Title, Txt } from "@/kit";
import { DarkButton } from "../chrome/DarkButton";
import type { PlayerLayout } from "../screenTokens";
import { Backdrop } from "./Backdrop";
import { CenterPage } from "./CenterPage";
import { useEndRating } from "./useEndRating";

interface Props {
  layout: PlayerLayout;
  item: PlaybackWatchItem;
  line: string | null;
  /** Ce qui suit ; `null` : rien, c'était le dernier. */
  next: PlaybackWatchEpisode | null;
  /** Le décompte de la suite ; `null` : elle attend qu'on la lance. */
  countdown: number | null;
  onNext: () => void;
  /** Noter, c'est rester : la suite ne part plus seule. */
  onStay: () => void;
  onAgain: () => void;
  onDone: () => void;
}

/** La fin : ce qu'on vient de voir, le noter, la suite. */
export const EndPage = memo(function EndPage({ layout, item, line, next, countdown, onNext, onStay, onAgain, onDone }: Props) {
  const { t } = useTranslation("player");
  const rating = useEndRating(item.itemId);
  const when = countdown !== null ? t("mobile.nextIn", { seconds: countdown }) : t("upNext");
  return (
    <View accessibilityViewIsModal style={StyleSheet.absoluteFill}>
      <Backdrop image={item.posterUrl} light={0.5} />
      <CenterPage layout={layout}>
        <Txt color="rgba(255, 255, 255, 0.8)" center>{t("mobile.justWatched")}</Txt>
        <GiantTitle size="film" max={layout.land && !layout.pad ? 58 : 68} lines={2} center>{item.title}</GiantTitle>
        {item.isEpisode && line ? <Txt kind="meta" color="rgba(255, 255, 255, 0.8)" center style={st.line}>{line}</Txt> : null}
        {/* Sa place est gardée tant que le moteur ne sait pas si ce titre se note. */}
        <View style={st.stars}>
          {rating ? (
            <RateStars value={rating.stars} label={t("mobile.rate")} spoken={t("mobile.rated", { score: rating.stars })} onRate={(stars) => { onStay(); rating.rate(stars); }} />
          ) : null}
        </View>
        {next ? (
          <Press label={`${when}, ${next.title}`} onPress={onNext} scale={0.98} style={st.next}>
            <View style={st.picture}>
              <Picture source={next.imageUrl} shape="wide" name={next.title}>
                <View style={st.play}><Icon name="play-fill" size={18} color="#141018" /></View>
              </Picture>
            </View>
            <View style={st.words}>
              <Txt kind="note" num color="rgba(255, 255, 255, 0.75)">{when}</Txt>
              <Title size="item" lines={2}>{next.title}</Title>
            </View>
          </Press>
        ) : null}
        <View style={st.actions}>
          <DarkButton icon="arrow_clockwise-bold" onPress={onAgain}>{t("mobile.watchAgain")}</DarkButton>
          <Button kind="white" onPress={onDone}>{t("mobile.done")}</Button>
        </View>
      </CenterPage>
    </View>
  );
});

const st = StyleSheet.create({
  line: { marginTop: 6 },
  stars: { height: 44, marginTop: 10, marginBottom: 18 },
  next: { flexDirection: "row", gap: 14, alignItems: "center", width: "100%", maxWidth: 400, padding: 12, borderRadius: 22, backgroundColor: "rgba(38, 38, 41, 0.78)" },
  picture: { width: 150 },
  play: { position: "absolute", left: "50%", top: "50%", width: 40, height: 40, margin: -20, borderRadius: 20, backgroundColor: "#ffffff", alignItems: "center", justifyContent: "center", paddingLeft: 2 },
  words: { flex: 1, gap: 2 },
  actions: { flexDirection: "row", justifyContent: "center", gap: 10, marginTop: 16 },
});
