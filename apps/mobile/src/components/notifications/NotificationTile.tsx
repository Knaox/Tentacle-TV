import { memo, useState } from "react";
import { StyleSheet } from "react-native";
import Animated from "react-native-reanimated";
import { Image } from "expo-image";
import type { NotificationRow } from "@tentacle-tv/core/generated/NotificationRow";
import { Icon, useSkin, type FillRole, type IconName, type TextRole } from "@/kit";
import { useJellyfinBase } from "@/session/useAppSession";
import { pictureIdOf } from "./centerRules";

/** La famille d'une notification, dite par le moteur (`visual.glyph`), dans les icônes de l'app. */
const GLYPHS: Record<string, IconName> = {
  available: "check_circle-regular", progress: "truck-regular", pending: "hourglass-regular", blocked: "warning-regular",
  declined: "prohibit-regular", failed: "x_circle-regular", ticket: "lifebuoy-regular", family: "users_three-regular",
  watchlist: "bookmark_simple-regular", request: "clock-regular", title: "film_strip-regular",
};
export const TONES: Record<string, { fill: FillRole; ink: TextRole; tag: "ok" | "key" | "warn" | "bad" }> = {
  success: { fill: "okBg", ink: "ok", tag: "ok" }, info: { fill: "soft", ink: "key", tag: "key" },
  warning: { fill: "warnBg", ink: "warn", tag: "warn" }, danger: { fill: "badBg", ink: "bad", tag: "bad" },
};

export const NotificationTile = memo(function NotificationTile({ row }: { row: NotificationRow }) {
  const { styles } = useSkin();
  const base = useJellyfinBase();
  const id = pictureIdOf(row);
  const [broken, setBroken] = useState<string | null>(null);
  const tone = row.visual.tone ? TONES[row.visual.tone] : undefined;
  return (
    <Animated.View style={[st.tile, id && broken !== id ? st.poster : null, styles.fill[tone?.fill ?? "fill2"]]}>
      <Icon name={GLYPHS[row.visual.glyph] ?? "bell-regular"} size={21} tone={tone?.ink ?? "ink2"} />
      {id && broken !== id ? (
        <Image
          source={`${base}/Items/${encodeURIComponent(id)}/Images/Primary?maxWidth=160&quality=85`} recyclingKey={id}
          style={StyleSheet.absoluteFill} contentFit="cover" transition={160} onError={() => setBroken(id)} accessible={false}
        />
      ) : null}
    </Animated.View>
  );
});

const st = StyleSheet.create({
  poster: { height: 64 },
  tile: { width: 44, height: 44, borderRadius: 11, alignItems: "center", justifyContent: "center", overflow: "hidden" },
});
