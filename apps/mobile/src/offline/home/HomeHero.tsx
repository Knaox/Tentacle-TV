import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import type { OfflineHomeCard } from "@tentacle-tv/core/generated/OfflineHomeCard";
import { Button, FilmTitle, Scene, Tag, Txt, useKitSize, useSceneHeight } from "@/kit";
import { usePlay } from "@/player/openPlayer";
import { backdropOf, logoOf } from "../parts/localArt";
import { nameText, timeText, type Say } from "../parts/words";
import { useOfflineMode } from "../useOfflineMode";

/** Ce qu'on reprend, en grand : son image et son logo sont ceux gardés sur l'appareil. */
export const HomeHero = memo(function HomeHero({ card }: { card: OfflineHomeCard }) {
  const { t } = useTranslation(["offline", "downloads"]);
  const say = t as Say;
  const router = useRouter();
  const { pad } = useKitSize();
  const height = useSceneHeight("page");
  const play = usePlay(card.playItemId);
  const offline = useOfflineMode();
  const begun = card.percent !== null;
  const episode = card.name.key !== null;
  // Un épisode porte le nom et le logo de sa série ; lui se dit dessous.
  const title = episode ? card.name.series : card.name.title;
  const facts = [
    episode ? nameText({ ...card.name, key: "downloads:episodeLine" }, say) : null,
    card.minutesLeft === null ? null : t("offline:minutesToGo", { time: timeText(card.minutesLeft, say) }),
  ].filter(Boolean).join(", ");
  return (
    <Scene picture={backdropOf(card.itemId)} height={height} origin={`media:${card.detailId}`}>
      {offline ? <Tag icon="wifi_slash-regular" style={st.tag}>{t("offline:homeTag")}</Tag> : null}
      <FilmTitle title={title} logo={logoOf(card.itemId)} max={pad ? 104 : 96} width={pad ? 620 : undefined} style={st.title} />
      <Txt tone="ink2" style={st.lead}>{facts || t(begun ? "offline:homeResume" : "offline:homeStart")}</Txt>
      <View style={st.gestures}>
        <Button kind="action" size="big" icon="play-fill" label={`${t(begun ? "offline:homeResumeButton" : "offline:play")} ${title}`} onPressIn={play.aim} onPress={play.open}>
          {t(begun ? "offline:homeResumeButton" : "offline:play")}
        </Button>
        <Button kind="glass" size="big" onPress={() => router.push("/on-device")}>{t("offline:manage")}</Button>
      </View>
    </Scene>
  );
});

const st = StyleSheet.create({
  tag: { alignSelf: "flex-start" },
  title: { marginTop: 10 },
  lead: { marginTop: 10 },
  gestures: { flexDirection: "row", flexWrap: "wrap", gap: 10, marginTop: 16 },
});
