/**
 * La pochette, aussi grande que la place le permet. De côté, un autre titre : elle suit le doigt, celles d'à côté sont prêtes.
 * En pause elle recule. D'un titre à l'autre, l'image fond dans la suivante.
 */
import { memo, useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { GestureDetector } from "react-native-gesture-handler";
import Animated, { useAnimatedStyle, useSharedValue } from "react-native-reanimated";
import { Image } from "expo-image";
import { useTranslation } from "react-i18next";
import { Icon, useSkin } from "@/kit";
import { timeTo } from "@/kit/motion";
import { useCover } from "../useCover";
import { useMiniGestures } from "../useMiniGestures";
import { useMusic } from "../useMusic";

/** Sous une pochette qui flotte : large, et teintée en clair, où une ombre noire salirait la page. */
const SHADOW = { dark: "0px 44px 80px -34px rgba(0, 0, 0, 0.9)", light: "0px 30px 60px -26px rgba(36, 29, 51, 0.42)" } as const;
const PAUSED = 0.88;

export const CoverStage = memo(function CoverStage({ radius }: { radius: number }) {
  const [side, setSide] = useState(0);
  return (
    <View style={st.stage} onLayout={({ nativeEvent: { layout } }) => setSide(Math.floor(Math.min(layout.width, layout.height)))}>
      {side > 0 ? <Cover side={side} radius={radius} /> : null}
    </View>
  );
});

function Cover({ side, radius }: { side: number; radius: number }) {
  const { t } = useTranslation("music");
  const { styles, mode } = useSkin();
  const title = useMusic((view) => view.snapshot.current?.title ?? "");
  const uri = useCover(useMusic((view) => view.artwork), useMusic((view) => view.snapshot.current?.artworkUrl));
  const hasNext = useMusic((view) => view.hasNext);
  const playing = useMusic((view) => view.snapshot.wantsPlay);
  useNeighbours();
  const { gesture, content } = useMiniGestures({ hasNext, lifts: false });
  const size = useSharedValue(playing ? 1 : PAUSED);
  useEffect(() => { size.value = timeTo(playing ? 1 : PAUSED, 500); }, [playing, size]);
  const rest = useAnimatedStyle(() => ({ transform: [{ scale: size.value }] }));
  const [broken, setBroken] = useState<string | null>(null);
  return (
    <GestureDetector gesture={gesture}>
      <Animated.View style={content} accessible accessibilityRole="image" accessibilityLabel={t("listening.cover", { title })}>
        <Animated.View style={[{ width: side, height: side, borderRadius: radius, boxShadow: SHADOW[mode] }, st.cover, rest, styles.fill.bg2]}>
          <View style={[StyleSheet.absoluteFill, st.clip, { borderRadius: radius }]}>
            {uri && uri !== broken
              ? <Image source={uri} style={StyleSheet.absoluteFill} contentFit="cover" transition={FADE} priority="high" onError={() => setBroken(uri)} accessible={false} />
              : <View style={st.empty}><Icon name="music_notes-regular" size={Math.round(side * 0.2)} tone="ink3" /></View>}
          </View>
        </Animated.View>
      </Animated.View>
    </GestureDetector>
  );
}

/** Les deux pochettes d'à côté, prêtes avant le geste. */
function useNeighbours(): void {
  const next = useMusic((view) => view.nextArtwork);
  const previous = useMusic((view) => view.previousArtwork);
  useEffect(() => {
    const wanted = [next, previous].filter((uri): uri is string => !!uri);
    if (wanted.length > 0) void Image.prefetch(wanted).catch(() => undefined);
  }, [next, previous]);
}

const FADE = { duration: 420, effect: "cross-dissolve" } as const;

const st = StyleSheet.create({
  stage: { flex: 1, alignItems: "center", justifyContent: "center" },
  cover: { borderCurve: "continuous" },
  clip: { overflow: "hidden", borderCurve: "continuous" },
  empty: { flex: 1, alignItems: "center", justifyContent: "center" },
});
