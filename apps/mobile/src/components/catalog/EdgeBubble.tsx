/** Ce que le doigt lit en glissant sur le bord d'un mur : un repère en grand (« M », « Années 1990 »), le titre, son année. */
import { memo } from "react";
import { StyleSheet } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import { Glass, Title, Txt, glassInks, useSkin } from "@/kit";
import type { EdgeTouch } from "./useEdgeTouch";

interface EdgeBubbleProps {
  touch: EdgeTouch;
  vertical: boolean;
  tile: TitleTile;
  /** Le repère du titre, écrit en grand. */
  mark?: string;
  /** Ce qui sépare la bulle du bord de l'écran. */
  away: number;
}

const WIDE = 240;

export const EdgeBubble = memo(function EdgeBubble({ touch, vertical, tile, mark, away }: EdgeBubbleProps) {
  const { mode } = useSkin();
  const { long, along, held } = touch;
  const tall = mark ? 84 : 62;
  const place = useAnimatedStyle(() => ({
    opacity: held.value,
    transform: vertical
      ? [{ translateY: Math.min(long.value - tall, Math.max(0, along.value - tall / 2)) }]
      : [{ translateX: Math.min(long.value - WIDE, Math.max(0, along.value - WIDE / 2)) }],
  }), [vertical, tall]);
  return (
    <Animated.View pointerEvents="none" style={[vertical ? [st.standing, { right: away }] : st.lying, place]}>
      <Glass radius={20} />
      {mark ? <Title size="section" lines={1}>{mark}</Title> : null}
      <Txt kind={mark ? "note" : "strong"} tone={mark ? glassInks(mode).word : "ink"} lines={1}>{tile.title}</Txt>
      {tile.year && !mark ? <Txt kind="note" tone={glassInks(mode).word} num>{String(tile.year)}</Txt> : null}
    </Animated.View>
  );
});

const st = StyleSheet.create({
  standing: { position: "absolute", top: 0, maxWidth: 230, minHeight: 56, paddingHorizontal: 18, paddingVertical: 10, justifyContent: "center" },
  lying: { position: "absolute", left: 0, top: -72, width: WIDE, minHeight: 60, paddingHorizontal: 18, paddingVertical: 10, alignItems: "center", justifyContent: "center" },
});
