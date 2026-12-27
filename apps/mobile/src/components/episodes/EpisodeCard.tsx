import { memo, useCallback } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { LibraryFicheCard } from "@tentacle-tv/core/generated/LibraryFicheCard";
import { useFicheFace } from "@/components/detail/ficheFace";
import { Icon, Picture, PictureProgress, Press, Ring, RoundButton, SeenMark, Txt } from "@/kit";
import { usePlay } from "@/player/openPlayer";
import { openTitleSheet } from "@/title/titleSheetStore";
import { lengthText } from "@/title/titleWords";
import { useKeepOffline } from "@/title/useKeepOffline";
import { haptic } from "@/utils/haptics";

interface EpisodeCardProps {
  card: LibraryFicheCard;
  /** Celui qu'on reprendra, ou celui dont c'est la fiche. */
  current?: boolean;
}

/** UN ÉPISODE : son image se lance, son nom et ce qu'il en reste dessous ; le garder, et tous ses gestes. */
export const EpisodeCard = memo(function EpisodeCard({ card, current }: EpisodeCardProps) {
  const { t } = useTranslation("titleMobile");
  const { aim, open } = usePlay(card.id);
  const keep = useKeepOffline(card);
  const skin = useFicheFace();
  const more = useCallback(() => { haptic("longPress"); openTitleSheet({ id: card.id, title: card.name, skin }); }, [card.id, card.name, skin]);
  const title = card.indexNumber !== null ? t("episodeTitle", { number: card.indexNumber, name: card.name }) : card.name;
  const started = card.progressPercent > 0 && !card.watched;
  const minutes = started ? card.remainingMinutes : card.runtimeMinutes;
  const time = minutes ? (started ? t("remaining", { time: lengthText(minutes, t) }) : lengthText(minutes, t)) : null;
  return (
    <View>
      <Press
        label={[title, time, card.watched ? t("watched") : null].filter(Boolean).join(", ")} holdLabel={t("moreGestures")}
        onPressIn={aim} onPress={open} onLongPress={more}
      >
        <Picture source={card.imageUrl} still={started ? card.resumeFrame : null} shape="wide" radius={16} name={card.name}>
          <View pointerEvents="none" style={st.center}><View style={st.disc}><Icon name="play-fill" size={18} color="#ffffff" /></View></View>
          {card.watched ? <SeenMark /> : null}
          {started ? <PictureProgress value={card.progressPercent / 100} /> : null}
        </Picture>
        {current ? <Ring radius={16} /> : null}
      </Press>
      <View style={st.head}>
        <Txt kind="row" lines={2} style={st.name}>{title}</Txt>
        <View style={st.tools}>
          {keep ? (
            <RoundButton
              kind="quiet" size={36} label={keep.state === "idle" ? t("episodeKeep") : keep.label} busy={keep.state === "active"} onPress={keep.open}
              icon={keep.state === "kept" ? "check-bold" : "arrow_line_down-regular"}
            />
          ) : null}
          <RoundButton kind="quiet" size={36} icon="dots_three-bold" label={`${t("moreGestures")}, ${card.name}`} onPress={more} />
        </View>
      </View>
      {time ? <Txt kind="note" tone="ink3" num>{time}</Txt> : null}
      {card.overview ? <Txt kind="note" tone="ink2" lines={2} style={st.story}>{card.overview}</Txt> : null}
    </View>
  );
});

const st = StyleSheet.create({
  center: { ...StyleSheet.absoluteFillObject, alignItems: "center", justifyContent: "center" },
  disc: { width: 46, height: 46, borderRadius: 23, alignItems: "center", justifyContent: "center", backgroundColor: "rgba(18, 18, 18, 0.62)" },
  head: { flexDirection: "row", alignItems: "flex-start", gap: 8, marginTop: 10 },
  name: { flex: 1, minWidth: 0, paddingTop: 7 },
  tools: { flexDirection: "row", marginRight: -8 },
  story: { marginTop: 4 },
});
