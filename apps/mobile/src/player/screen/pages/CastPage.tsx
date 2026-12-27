import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { PlaybackWatchItem } from "@tentacle-tv/core/generated/PlaybackWatchItem";
import { Icon, Txt } from "@/kit";
import type { PlayerLayout } from "../screenTokens";
import { Backdrop } from "./Backdrop";

/** Le film est ailleurs (une télé, un récepteur AirPlay) : son décor à la place de l'image, et où il se lit. */
export const CastPage = memo(function CastPage({ layout, item, said }: { layout: PlayerLayout; item: PlaybackWatchItem | null; said: string }) {
  const { t } = useTranslation("player");
  return (
    <View pointerEvents="none" style={StyleSheet.absoluteFill}>
      <Backdrop image={item?.posterUrl ?? null} />
      <View style={[st.where, { top: layout.headBottom + (layout.land && !layout.pad ? 0 : 40) }]}>
        <Icon name="television-regular" size={26} color="#ffffff" />
        <Txt kind="strong" color="#ffffff" center>{said}</Txt>
        {layout.land && !layout.pad ? null : <Txt kind="note" color="rgba(255, 255, 255, 0.75)" center>{t("cast.hint")}</Txt>}
      </View>
    </View>
  );
});

const st = StyleSheet.create({
  where: { position: "absolute", left: 24, right: 24, alignItems: "center", gap: 6 },
});
