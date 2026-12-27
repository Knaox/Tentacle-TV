/** La série en cours d'une bibliothèque de séries : son image, son nom, la saison en jauges bout à bout. */
import { memo, useCallback } from "react";
import { StyleSheet, View } from "react-native";
import { Image } from "expo-image";
import Animated from "react-native-reanimated";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import type { SeriesNow } from "@tentacle-tv/core/generated/SeriesNow";
import { Button, DarkSkin, FilmTitle, Press, SkinFade, SplitProgress, StillImage, Txt, useKitSize, useSkin } from "@/kit";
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
  const banner = card.bannerUrl ? <Image source={card.bannerUrl} style={StyleSheet.absoluteFill} contentFit="cover" transition={180} accessible={false} /> : null;
  // Une vignette de 320 points tient un téléphone ; étirée sur une tablette, elle serait floue : le décor y reste.
  const still = pad ? undefined : current?.frame;
  // Au téléphone, une image couchée : la série se reprend d'un appui, et le mur commence sur le même écran.
  const height = pad ? 360 : Math.round(width * 0.6);
  const inside = pad ? width - 68 : width - 32 - 130;
  return (
    <Press label={name} onPress={open} scale={0.985}>
      <Origin id={`media:${id}`} image={card.bannerUrl ?? undefined} radius={26}>
        <Animated.View style={[st.frame, { height }, styles.fill.stage]}>
          {still ? <StillImage frame={still}>{banner}</StillImage> : banner}
          <SkinFade role="stage" at={[0, 0.34, 0.6, 0.86, 1]} alphas={[0, 0.1, 0.55, 0.92, 1]} style={StyleSheet.absoluteFill} />
          <View style={[st.foot, pad && st.footPad]} pointerEvents="box-none">
            <View style={st.words} pointerEvents="none">
              <FilmTitle title={name} logo={card.logoUrl} max={pad ? 84 : 40} lines={pad ? 2 : 1} width={Math.min(inside, 420)} />
              {current ? <Txt kind="note" tone="ink2" lines={1}>{current.title}</Txt> : null}
              {episodes.length > 0 ? (
                <View style={st.season} accessible accessibilityLabel={t("mue:library.episodesSeen", { count: seen, total: episodes.length })}>
                  <SplitProgress values={episodes.map((episode) => episode.seen)} height={5} />
                </View>
              ) : null}
            </View>
            {current ? (
              <Button kind="action" size={pad ? undefined : "small"} icon="play-fill" onPress={() => openPlayer(current.id)}>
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
  foot: { position: "absolute", left: 18, right: 14, bottom: 16, flexDirection: "row", alignItems: "flex-end", gap: 14 },
  footPad: { left: 34, right: 34, bottom: 30, gap: 30 },
  words: { flex: 1, gap: 6 },
  season: { marginTop: 3, maxWidth: 420 },
});
