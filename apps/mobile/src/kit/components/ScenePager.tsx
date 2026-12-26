import { memo, useCallback, useEffect, useMemo, useRef, type ReactElement } from "react";
import { StyleSheet, View, type NativeScrollEvent, type NativeSyntheticEvent } from "react-native";
import Animated, {
  interpolateColor, useAnimatedScrollHandler, useAnimatedStyle, useReducedMotion, useSharedValue, type SharedValue,
} from "react-native-reanimated";

import { useFollowSkin, useKitSize, type SkinFace } from "../theme";

export interface ScenePagerProps<T> {
  items: readonly T[];
  keyOf: (item: T) => string;
  /** La peau de chaque page, dans le même ordre : l'app change de couleurs sous le doigt. */
  faces: SkinFace[];
  /** Une page. `artStyle` retient l'image pendant qu'on glisse : à donner à `Scene`. */
  render: (item: T, artStyle: object, index: number) => ReactElement;
  /** La page posée ; la changer y mène. */
  page: number;
  onPage: (index: number) => void;
  /** Reçoit la place du doigt (1,3…), pour ce qui la suit : les points, la rangée du dessous. */
  place?: SharedValue<number>;
  height: number;
}

/** Des scènes côte à côte : on glisse, l'image résiste, les couleurs de l'écran passent d'un film à l'autre. */
export function ScenePager<T>({ items, keyOf, faces, render, page, onPage, place: outer, height }: ScenePagerProps<T>) {
  const { width } = useKitSize();
  const own = useSharedValue(page);
  const place = outer ?? own;
  const list = useRef<Animated.ScrollView>(null);
  const settled = useRef(page);
  const still = useReducedMotion();
  useFollowSkin(faces, place, page);
  const scroll = useAnimatedScrollHandler((event) => { place.value = event.contentOffset.x / width; }, [width]);
  useEffect(() => {
    if (settled.current === page) return;
    settled.current = page;
    list.current?.scrollTo({ x: page * width, animated: !still });
  }, [page, width, still]);
  // La tablette tourne : la page posée reste la même, à sa nouvelle place.
  useEffect(() => { list.current?.scrollTo({ x: settled.current * width, animated: false }); }, [width]);
  const rest = useCallback((event: NativeSyntheticEvent<NativeScrollEvent>) => {
    const index = Math.round(event.nativeEvent.contentOffset.x / width);
    if (index === settled.current) return;
    settled.current = index;
    onPage(index);
  }, [width, onPage]);
  return (
    <Animated.ScrollView
      ref={list}
      horizontal
      pagingEnabled
      bounces={false}
      overScrollMode="never"
      showsHorizontalScrollIndicator={false}
      scrollEventThrottle={8}
      onScroll={scroll}
      onMomentumScrollEnd={rest}
      contentOffset={{ x: page * width, y: 0 }}
      style={{ height }}
    >
      {items.map((item, index) => (
        <Page key={keyOf(item)} index={index} place={place} width={width}>{(artStyle) => render(item, artStyle, index)}</Page>
      ))}
    </Animated.ScrollView>
  );
}

/** L'image d'une page suit le doigt à un quart de sa course : elle semble plus loin que le texte. */
function Page({ index, place, width, children }: { index: number; place: SharedValue<number>; width: number; children: (artStyle: object) => ReactElement }) {
  const still = useReducedMotion();
  const style = useAnimatedStyle(() => {
    const away = Math.min(1, Math.max(-1, place.value - index));
    return { transform: [{ translateX: still ? 0 : away * width * 0.26 }, { scale: 1.02 }] };
  }, [width, index]);
  return <View style={{ width, overflow: "hidden" }}>{children(style)}</View>;
}

/** Où l'on en est dans une suite : des points, celui du moment s'allonge sous le doigt. */
export const Pips = memo(function Pips({ count, place, label }: { count: number; place: SharedValue<number>; label?: string }) {
  const dots = useMemo(() => Array.from({ length: Math.min(count, 12) }, (_, i) => i), [count]);
  if (count < 2) return null;
  return (
    <View style={st.pips} accessible={!!label} accessibilityLabel={label}>
      {dots.map((index) => <Pip key={index} index={index} place={place} />)}
    </View>
  );
});

function Pip({ index, place }: { index: number; place: SharedValue<number> }) {
  // Une pastille de 18 points dont on ne montre que 6 : elle s'étire, la rangée ne se remet pas en page.
  const style = useAnimatedStyle(() => {
    const near = 1 - Math.min(1, Math.abs(place.value - index));
    return { transform: [{ scaleX: 0.34 + 0.66 * near }], backgroundColor: interpolateColor(near, [0, 1], ["rgba(255,255,255,0.36)", "#ffffff"]) };
  });
  return <Animated.View style={[st.pip, style]} />;
}

const st = StyleSheet.create({
  pips: { flexDirection: "row", gap: 0 },
  pip: { width: 18, height: 6, borderRadius: 3, marginHorizontal: -2 },
});
