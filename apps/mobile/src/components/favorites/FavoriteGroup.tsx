/** L'en-tête d'un groupe de favoris : son nom, son compte ; toute la ligne le replie. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import type { FavoritesGroupLabel } from "@tentacle-tv/core/generated/FavoritesGroupLabel";
import { Icon, Press, Title, Txt } from "@/kit";
import { useCounts } from "@/hooks/useCounts";

export const GroupHead = memo(function GroupHead({ label, count, folded, onToggle }: { label: FavoritesGroupLabel; count: number; folded: boolean; onToggle: () => void }) {
  const { t } = useTranslation("favorites");
  const { written } = useCounts();
  const name = label.text ?? (label.key ? (t(label.key as never, label.params as never) as unknown as string) : "");
  return (
    <Press label={`${name}, ${written(count)}`} state={{ expanded: !folded }} scale={0.985} onPress={onToggle} style={st.head}>
      <Title size="section" lines={1} style={st.name}>{name}</Title>
      <Txt kind="meta" tone="ink3" num>{written(count)}</Txt>
      <View style={st.grow} />
      <Icon name={folded ? "caret_right-bold" : "caret_down-bold"} size={15} tone="ink3" />
    </Press>
  );
});

const st = StyleSheet.create({
  head: { flexDirection: "row", alignItems: "center", gap: 10, minHeight: 52, marginTop: 16 },
  name: { flexShrink: 1 },
  grow: { flex: 1 },
});
