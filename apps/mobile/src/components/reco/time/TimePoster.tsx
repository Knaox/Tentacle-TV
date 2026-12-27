import { memo, useCallback } from "react";
import { StyleSheet } from "react-native";
import Animated, { useAnimatedStyle, type SharedValue } from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { useRouter } from "expo-router";
import type { TimeBudgetPick } from "@tentacle-tv/core/generated/TimeBudgetPick";
import { PosterCard, Txt } from "@/kit";
import { fadeTo } from "@/kit/motion";
import { durationText } from "@/components/titles/words";

/** Ce qui ne tient pas : éteint, et encore reconnaissable. */
const DIM = 0.24;

interface TimePosterProps {
  pick: TimeBudgetPick;
  /** Sa place dans la liste : les `fits` premiers tiennent. */
  index: number;
  fits: SharedValue<number>;
  width: number;
}

/** Un titre de la soirée, et le temps qu'il prend. Il s'allume et s'éteint sur le fil d'interface. */
export const TimePoster = memo(function TimePoster({ pick, index, fits, width }: TimePosterProps) {
  const { t } = useTranslation();
  const router = useRouter();
  const { id, name, episode, poster, minutes, started } = pick;
  const open = useCallback(() => router.push(`/media/${id}`), [router, id]);
  const light = useAnimatedStyle(() => ({ opacity: fadeTo(index < fits.value ? 1 : DIM, 250) }), [index]);
  const time = started ? t("homeMobile:left", { time: durationText(t, minutes) }) : durationText(t, minutes);
  const title = episode ? t(episode[0] === 0 ? "homeMobile:specialOf" : "homeMobile:episodeOf", { series: name, season: episode[0], episode: episode[1] }) : name;
  return (
    <Animated.View style={light}>
      <PosterCard bare width={width} title={title} picture={poster} spoken={time} origin={`media:${id}`} onPress={open} />
      <Txt kind="cardNote" tone={started ? "key" : "ink3"} num lines={1} style={st.time}>{time}</Txt>
    </Animated.View>
  );
});

const st = StyleSheet.create({ time: { marginTop: 6 } });
