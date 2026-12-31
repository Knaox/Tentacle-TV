/**
 * Octave mobile — une ÉTAGÈRE : un titre (et « Tout voir »), une rangée de cartes jusqu'aux bords de l'écran, qui ne monte que
 * ce qui se voit. Vide, elle ne s'écrit pas. Un nouvel ordre (écoutes relues) est une rangée neuve (`listOrder`).
 */
import { memo, useCallback, type ReactElement } from "react";
import { FlatList, StyleSheet, View, type ListRenderItemInfo } from "react-native";
import { useTranslation } from "react-i18next";
import type { MusicAlbum } from "@tentacle-tv/shared/music";
import { Bone, DarkSkin, Section, WaitingRail, useGutters } from "@/kit";
import { listOrderIdentity } from "../../layout/listOrder";
import { useShelfWarmup } from "../env/albumWarmupScope";
import { usePageMetrics } from "./pageStyle";

interface ShelfProps<T> {
  title: string;
  hint?: string;
  items: readonly T[];
  keyOf: (item: T) => string;
  render: (item: T, width: number) => ReactElement;
  onSeeAll?: () => void;
  /** Le libellé du lien de tête (d'office « Tout voir »). */
  actionLabel?: string;
  width?: number;
  /** L'album d'une carte, pour le préparer quand elle s'arrête à l'écran (`albumWarmupScope.tsx`). */
  albumOf?: (item: T) => MusicAlbum | null;
  /** Des noms posés sur une couleur sombre : ils se lisent en blanc, en thème clair aussi. Le titre de l'étagère, lui, suit la page. */
  dark?: boolean;
}

const GAP = 12;

function ShelfInner<T>({ title, hint, items, keyOf, render, onSeeAll, actionLabel, width, albumOf, dark }: ShelfProps<T>) {
  const { t } = useTranslation("music");
  const { card } = usePageMetrics();
  const { left, right } = useGutters();
  const wide = width ?? card;
  const { ref, ...warmup } = useShelfWarmup(albumOf);
  const renderItem = useCallback(({ item }: ListRenderItemInfo<T>) => render(item, wide), [render, wide]);
  if (items.length === 0) return null;
  const rail = (
    <FlatList
      key={listOrderIdentity(items.map(keyOf))} {...warmup} horizontal data={items as T[]} keyExtractor={keyOf} renderItem={renderItem}
      getItemLayout={(_, index) => ({ length: wide, offset: left + index * (wide + GAP), index })} ItemSeparatorComponent={Gap}
      showsHorizontalScrollIndicator={false} initialNumToRender={4} maxToRenderPerBatch={4} windowSize={3}
      style={[st.rail, { marginLeft: -left, marginRight: -right }]} contentContainerStyle={{ paddingLeft: left, paddingRight: right, paddingVertical: 5 }}
    />
  );
  return (
    <View ref={ref} collapsable={false}>
      <Section title={title} note={hint} more={onSeeAll ? (actionLabel ?? t("common.seeAll")) : undefined} onMore={onSeeAll}>
        {dark ? <DarkSkin>{rail}</DarkSkin> : rail}
      </Section>
    </View>
  );
}

const Gap = () => <View style={st.gap} />;

export const Shelf = memo(ShelfInner) as typeof ShelfInner;

/** `albumOf` d'une étagère dont chaque carte EST un album. */
export const albumSelf = (album: MusicAlbum): MusicAlbum => album;

/** L'attente d'une étagère : un titre, et des cartes à leur place. */
export function ShelfSkeleton() {
  const { card } = usePageMetrics();
  return <View style={st.waiting}><Bone width={170} height={24} radius={8} /><WaitingRail width={card} height={card} /></View>;
}

const st = StyleSheet.create({
  rail: { overflow: "visible", marginVertical: -5, flexGrow: 0 },
  gap: { width: GAP },
  waiting: { marginTop: 36, gap: 16 },
});
