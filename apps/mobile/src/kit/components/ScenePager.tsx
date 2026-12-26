import { memo, useCallback, useEffect, useMemo, useRef, type ReactElement } from "react";
import { StyleSheet, View, type NativeScrollEvent, type NativeSyntheticEvent } from "react-native";
import Animated, {
  useAnimatedScrollHandler, useAnimatedStyle, useReducedMotion, useSharedValue, type SharedValue,
} from "react-native-reanimated";
import { afterDraw } from "../motion/afterDraw";

import { DarkSkin, useFollowSkin, useKitSize, type SkinFace } from "../theme";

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
  const scroll = useAnimatedScrollHandler((event) => {
    const next = event.contentOffset.x / width;
    afterDraw(() => { place.value = next; });
  }, [width]);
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
    // Une fois pour toutes les pages : en clair, chaque `Scene` poserait sinon son propre jeu de styles sombres.
    <DarkSkin>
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
        // La page posée et ses deux voisines : les autres ne montent ni image ni verre. On ne glisse que d'une page à la fois.
        Math.abs(index - page) > 1
          ? <View key={keyOf(item)} style={{ width }} />
          : <Page key={keyOf(item)} index={index} place={place} width={width}>{(artStyle) => render(item, artStyle, index)}</Page>
      ))}
    </Animated.ScrollView>
    </DarkSkin>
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

const DOT = 6;
const GAP = 5;
/** Ce que la pastille du moment prend de plus qu'un point. */
const MORE = 12;

/** Où l'on en est dans une suite : une pastille glisse sous le doigt, les points s'écartent devant elle. */
export const Pips = memo(function Pips({ count, place, label }: { count: number; place: SharedValue<number>; label?: string }) {
  const dots = useMemo(() => Array.from({ length: count }, (_, i) => i), [count]);
  const pill = useAnimatedStyle(() => ({ transform: [{ translateX: Math.min(count - 1, Math.max(0, place.value)) * (DOT + GAP) }] }), [count]);
  if (count < 2) return null;
  return (
    <View style={{ width: count * (DOT + GAP) - GAP + MORE, height: DOT }} accessible={!!label} accessibilityLabel={label}>
      {dots.map((index) => <Pip key={index} index={index} place={place} />)}
      <Animated.View style={[st.pip, st.pill, pill]} />
    </View>
  );
});

function Pip({ index, place }: { index: number; place: SharedValue<number> }) {
  const style = useAnimatedStyle(() => ({
    transform: [{ translateX: index * (DOT + GAP) + MORE * Math.min(1, Math.max(0, index - place.value)) }],
  }), [index]);
  return <Animated.View style={[st.pip, st.dot, style]} />;
}

const st = StyleSheet.create({
  pip: { position: "absolute", left: 0, top: 0, height: DOT, borderRadius: DOT / 2 },
  dot: { width: DOT, backgroundColor: "rgba(255, 255, 255, 0.36)" },
  pill: { width: DOT + MORE, backgroundColor: "#ffffff" },
});
