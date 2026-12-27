/** Ce que j'ai à portée : mes listes, cet appareil, mon groupe. Deux par ligne, une tuile seule prend la ligne. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import { useCoreFeature, useCoreQuery, useWatchTogetherOrIdle } from "@tentacle-tv/api-client";
import { useCounts } from "@/hooks/useCounts";
import { useOfflineVisibility } from "@/hooks/offline/useOfflineVisibility";
import { Icon, Press, Txt, useSkin, type IconName } from "@/kit";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { openWtSheet } from "@/watchTogether/wtSheets";

interface TileProps {
  icon: IconName;
  name: string;
  note: string;
  onPress: () => void;
}

export function Tiles() {
  const { t } = useTranslation(["nav", "settingsMobile", "offline", "watchTogether"]);
  const router = useRouter();
  const { counted } = useCounts();
  const offline = useOfflineMode();
  const together = useCoreFeature("watchTogether.session");
  const { visible, ready, active } = useOfflineVisibility();
  const { data: lists } = useCoreQuery(offline ? null : { domain: "accounts", type: "handheldLists" } as const);
  const { room, invites } = useWatchTogetherOrIdle();
  const titles = (count: number | null | undefined) => (count == null ? "" : t("nav:libraryTitles", counted(count)));
  const group = room ? t("settingsMobile:me.inGroup", { count: room.members.length }) : invites.length > 0 ? t("settingsMobile:me.invited", { count: invites.length }) : t("settingsMobile:me.groupNote");
  const tiles: (TileProps & { key: string })[] = [
    ...(offline ? [] : [
      { key: "watchlist", icon: "bookmark_simple-fill" as const, name: t("nav:myList"), note: titles(lists?.watchlist), onPress: () => router.push("/watchlist") },
      { key: "favorites", icon: "heart-fill" as const, name: t("nav:myFavorites"), note: titles(lists?.favorites), onPress: () => router.push("/favorites") },
    ]),
    ...(visible ? [{
      key: "device", icon: "device_mobile-regular" as const, name: t("nav:onDevice"), onPress: () => router.push("/on-device"),
      note: active > 0 ? t("offline:countActive", { count: active }) : ready > 0 ? titles(ready) : t("settingsMobile:me.nothingKept"),
    }] : []),
    ...(together && !offline ? [{ key: "group", icon: "users_three-regular" as const, name: t("watchTogether:yourGroup"), note: group, onPress: () => openWtSheet(!room && invites.length > 0 ? "inbox" : "room") }] : []),
  ];
  if (tiles.length === 0) return null;
  return <View style={st.tiles}>{tiles.map(({ key, ...tile }) => <Tile key={key} {...tile} />)}</View>;
}

const Tile = memo(function Tile({ icon, name, note, onPress }: TileProps) {
  const { styles } = useSkin();
  return (
    <Press label={note ? `${name}, ${note}` : name} scale={0.97} onPress={onPress} style={st.tile}>
      <Animated.View style={[StyleSheet.absoluteFill, st.ground, styles.fill.bg1]} />
      <Icon name={icon} size={21} tone="key" />
      <View style={st.words}>
        <Txt kind="strong" lines={2}>{name}</Txt>
        <Txt kind="note" tone="ink3" lines={1}>{note || " "}</Txt>
      </View>
    </Press>
  );
});

const st = StyleSheet.create({
  tiles: { flexDirection: "row", flexWrap: "wrap", gap: 10 },
  tile: { flexGrow: 1, flexBasis: "44%", minHeight: 70, flexDirection: "row", alignItems: "center", gap: 12, paddingHorizontal: 16, paddingVertical: 12 },
  ground: { borderRadius: 20 },
  words: { flex: 1, minWidth: 0 },
});
