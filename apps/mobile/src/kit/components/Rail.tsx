import { memo, useCallback, useMemo, useRef, type ReactElement, type ReactNode, type Ref } from "react";
import { FlatList, StyleSheet, View, type ListRenderItemInfo, type StyleProp, type ViewStyle, type ViewToken } from "react-native";

import { Txt } from "../text/Txt";
import { Title } from "../text/Title";
import { useGutters, useKitSize } from "../theme";
import { TextLink } from "./TextLink";

export interface RailProps<T> {
  items: readonly T[];
  keyOf: (item: T) => string;
  render: (item: T, index: number) => ReactElement;
  gap?: number;
  /** La largeur d'une carte, quand elles ont toutes la même : la rangée saute à une carte sans mesurer. */
  itemWidth?: number;
  listRef?: Ref<FlatList<T>>;
  /** Le rang de la dernière carte qui se voit, quand il change. */
  onSeen?: (last: number) => void;
  style?: StyleProp<ViewStyle>;
}

/**
 * Une rangée qui se fait glisser. Elle déborde des marges de la page jusqu'aux bords de l'écran, et ne monte que ce qui se
 * voit. Dans un panneau, elle reste dans le panneau. Rien n'a changé : ses cartes ne se redessinent pas.
 */
export const Rail = memo(OneRail) as typeof OneRail;

function OneRail<T>({ items, keyOf, render, gap = 12, itemWidth, listRef, onSeen, style }: RailProps<T>) {
  const { left, right } = useGutters();
  const renderItem = useCallback(({ item, index }: ListRenderItemInfo<T>) => render(item, index), [render]);
  const Gap = useMemo(() => function RailGap() { return <View style={{ width: gap }} />; }, [gap]);
  // `FlatList` refuse que ce crochet change : il lit le dernier donné.
  const told = useRef(onSeen);
  told.current = onSeen;
  const seen = useRef(({ viewableItems }: { viewableItems: ViewToken[] }) => {
    const last = viewableItems[viewableItems.length - 1]?.index;
    if (last != null) told.current?.(last);
  });
  return (
    <FlatList
      ref={listRef}
      onViewableItemsChanged={onSeen ? seen.current : undefined}
      horizontal
      data={items as T[]}
      keyExtractor={keyOf}
      renderItem={renderItem}
      ItemSeparatorComponent={Gap}
      getItemLayout={itemWidth ? (_, index) => ({ length: itemWidth, offset: left + index * (itemWidth + gap), index }) : undefined}
      showsHorizontalScrollIndicator={false}
      // Un titre qui arrive en tête ne déplace pas celui qu'on regarde ; au début de la rangée, on le voit arriver.
      maintainVisibleContentPosition={HOLD}
      initialNumToRender={4}
      maxToRenderPerBatch={4}
      windowSize={5}
      // Un liseré ou une ombre dépasse d'une carte : la rangée ne les coupe pas.
      style={[st.rail, { marginLeft: -left, marginRight: -right }, style]}
      contentContainerStyle={{ paddingLeft: left, paddingRight: right, paddingVertical: 5 }}
    />
  );
}

const HOLD = { minIndexForVisible: 0, autoscrollToTopThreshold: 24 } as const;

export interface SectionProps {
  title: string;
  /** Une ligne sous le titre. */
  note?: string;
  /** « Tout voir », ou un geste (« Garder la saison »). */
  more?: string;
  onMore?: () => void;
  /** À droite du titre, à la place de `more` : des points, une étiquette. */
  aside?: ReactNode;
  children: ReactNode;
  style?: StyleProp<ViewStyle>;
}

/** Une section de page : son titre, ce qu'on peut ouvrir de plus, son contenu. */
export const Section = memo(function Section({ title, note, more, onMore, aside, children, style }: SectionProps) {
  const { pad } = useKitSize();
  return (
    <View style={[{ marginTop: pad ? 44 : 36 }, style]}>
      <View style={[st.head, note ? st.tight : null]}>
        <Title size="section" lines={2} style={st.title}>{title}</Title>
        {aside ?? (more ? <TextLink label={`${more} : ${title}`} onPress={onMore}>{more}</TextLink> : null)}
      </View>
      {note ? <Txt kind="note" tone="ink3" style={st.note}>{note}</Txt> : null}
      {children}
    </View>
  );
});

const st = StyleSheet.create({
  rail: { overflow: "visible", marginVertical: -5, flexGrow: 0 },
  head: { flexDirection: "row", alignItems: "center", gap: 12, marginBottom: 14 },
  tight: { marginBottom: 6 },
  title: { flex: 1 },
  note: { marginBottom: 14 },
});
