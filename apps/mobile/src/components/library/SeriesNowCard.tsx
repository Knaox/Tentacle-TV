/** La série en cours d'une bibliothèque de séries : son image, son nom, la saison en jauges bout à bout. */
import { memo, useCallback } from "react";
import { StyleSheet, View } from "react-native";
import { Image } from "expo-image";
import Animated from "react-native-reanimated";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import type { SeriesNow } from "@tentacle-tv/core/generated/SeriesNow";
import { Button, DarkSkin, FilmTitle, Press, SkinFade, SplitProgress, Txt, useKitSize, useSkin } from "@/kit";
import { Origin } from "@/kit/navigation";
import { openPlayer } from "@/player/openPlayer";

export const SeriesNowCard = memo(function SeriesNowCard({ now, width }: { now: SeriesNow; width: number }) {
  return <DarkSkin><Card now={now} width={width} /></DarkSkin>;
});

function Card({ now, width }: { now: SeriesNow; width: number }) {
  const { t } = useTranslation(["mue", "common"]);
  const { pad } = useKitSize();
  const { styles } = useSkin();
  const router = useRouter();
  const { card, episodes } = now;
  const { Id: id, Name: name } = card.item;
  const open = useCallback(() => router.push(`/media/${id}`), [router, id]);
  const current = episodes.find((episode) => episode.current);
  const seen = episodes.filter((episode) => episode.seen >= 1).length;
  const height = pad ? 440 : Math.min(width * 0.96, 440);
  const inside = width - (pad ? 68 : 44);
  return (
    <Press label={name} onPress={open} scale={0.985}>
      <Origin id={`media:${id}`} image={card.bannerUrl ?? undefined} radius={26}>
        <Animated.View style={[st.frame, { height }, styles.fill.stage]}>
          {card.bannerUrl ? <Image source={card.bannerUrl} style={StyleSheet.absoluteFill} contentFit="cover" transition={180} accessible={false} /> : null}
          <SkinFade role="stage" at={[0, 0.34, 0.6, 0.86, 1]} alphas={[0, 0, 0.55, 0.94, 1]} style={StyleSheet.absoluteFill} />
          <View style={[st.words, { left: pad ? 34 : 22, right: pad ? 34 : 22, bottom: pad ? 30 : 22 }]} pointerEvents="box-none">
            <FilmTitle title={name} logo={card.logoUrl} max={84} lines={2} width={Math.min(inside, 420)} />
            {current ? <Txt tone="ink2" lines={1}>{current.title}</Txt> : null}
            {episodes.length > 0 ? (
              <View style={st.season} accessible accessibilityLabel={t("mue:library.episodesSeen", { count: seen, total: episodes.length })}>
                <SplitProgress values={episodes.map((episode) => episode.seen)} height={5} />
              </View>
            ) : null}
            {current ? (
              <Button kind="action" icon="play-fill" style={st.play} onPress={() => openPlayer(current.id)}>
                {t(current.seen > 0 ? "common:resume" : "common:play")}
              </Button>
            ) : null}
          </View>
        </Animated.View>
      </Origin>
    </Press>
  );
}

const st = StyleSheet.create({
  frame: { borderRadius: 26, overflow: "hidden" },
  words: { position: "absolute", gap: 9 },
  season: { marginTop: 4, maxWidth: 420 },
  play: { alignSelf: "flex-start", marginTop: 6 },
});
