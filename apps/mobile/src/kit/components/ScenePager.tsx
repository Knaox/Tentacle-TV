import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactElement } from "react";
import { StyleSheet, View, type NativeScrollEvent, type NativeSyntheticEvent } from "react-native";
import Animated, {
  useAnimatedScrollHandler, useAnimatedStyle, useReducedMotion, useSharedValue, type SharedValue,
} from "react-native-reanimated";

import { DarkSkin, useFollowSkin, useKitSize, type SkinFace } from "../theme";
import { jumpFaces, SceneJump, type Jump } from "./SceneJump";

export interface ScenePagerProps<T> {
  items: readonly T[];
  keyOf: (item: T) => string;
  /** La peau de chaque page, dans le même ordre : l'app change de couleurs sous le doigt. */
  faces: SkinFace[];
  /** Une page. `artStyle` retient l'image pendant qu'on glisse : à donner à `Scene`. */
  render: (item: T, artStyle: object, index: number) => ReactElement;
  /** La page posée. La changer y mène en fondu, sans défiler par celles d'entre deux ; le même titre à un autre rang ne bouge pas. */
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
  /** La peau a sa place à elle : pendant un saut, elle va droit d'un film à l'autre. */
  const skinAt = useSharedValue(page);
  const list = useRef<Animated.ScrollView>(null);
  const settled = useRef(page);
  const settledKey = useRef(items[page] === undefined ? "" : keyOf(items[page]));
  const [jump, setJump] = useState<Jump | null>(null);
  const worn = useMemo(() => (jump ? jumpFaces(faces, jump) : faces), [faces, jump]);
  useFollowSkin(worn, skinAt, page);
  const scroll = useAnimatedScrollHandler((event) => {
    place.value = event.contentOffset.x / width;
    skinAt.value = place.value;
  }, [width]);
  const put = useCallback((index: number) => {
    list.current?.scrollTo({ x: index * width, animated: false });
    place.value = index;
    skinAt.value = index;
  }, [width, place, skinAt]);

  const key = items[page] === undefined ? "" : keyOf(items[page]);
  useLayoutEffect(() => {
    const from = settled.current;
    const same = settledKey.current === key;
    settled.current = page;
    settledKey.current = key;
    if (from === page) return;
    // Le même titre, à un autre rang (une relecture) : on le suit, sans rien montrer.
    if (same) { setJump(null); put(page); return; }
    // Un saut pendant un saut : la page qui arrivait est posée, on repart d'elle.
    put(from);
    setJump({ from, to: page });
  }, [page, key, put]);
  const landed = useCallback(() => setJump(null), []);
  /** Où la liste naît. Ensuite elle suit le doigt et `put` : une nouvelle valeur ici la ferait sauter. */
  const [birth] = useState({ x: page * width, y: 0 });
  // La tablette tourne : la page posée reste la même, à sa nouvelle place.
  useEffect(() => { list.current?.scrollTo({ x: settled.current * width, animated: false }); }, [width]);

  const latest = useRef(items);
  latest.current = items;
  const rest = useCallback((event: NativeSyntheticEvent<NativeScrollEvent>) => {
    const index = Math.round(event.nativeEvent.contentOffset.x / width);
    const item = latest.current[index];
    if (index === settled.current || item === undefined) return;
    settled.current = index;
    settledKey.current = keyOf(item);
    onPage(index);
  }, [width, onPage, keyOf]);
  const shown = (index: number) => Math.abs(index - page) <= 1 || index === jump?.from;
  const target = jump ? items[jump.to] : undefined;
  return (
    // Une fois pour toutes les pages : en clair, chaque `Scene` poserait sinon son propre jeu de styles sombres.
    <DarkSkin>
      <View style={{ height }}>
        <Animated.ScrollView
          ref={list}
          horizontal
          pagingEnabled
          scrollEnabled={!jump}
          bounces={false}
          overScrollMode="never"
          showsHorizontalScrollIndicator={false}
          scrollEventThrottle={8}
          onScroll={scroll}
          onMomentumScrollEnd={rest}
          contentOffset={birth}
          style={{ height }}
        >
          {items.map((item, index) => (
            // La page posée et ses deux voisines : les autres ne montent ni image ni verre. On ne glisse que d'une page à la fois.
            shown(index)
              ? <Page key={keyOf(item)} index={index} place={place} width={width}>{(artStyle) => render(item, artStyle, index)}</Page>
              : <View key={keyOf(item)} style={{ width }} />
          ))}
        </Animated.ScrollView>
        {jump && target !== undefined ? (
          <SceneJump key={`${jump.from}:${keyOf(target)}`} jump={jump} place={place} skinAt={skinAt} onCovered={put} onLanded={landed}>
            {render(target, st.resting, jump.to)}
          </SceneJump>
        ) : null}
      </View>
    </DarkSkin>
  );
}

/** L'image dépasse un peu de son cadre : le doigt qui la retient n'en découvre pas le bord. */
const OVER = 1.02;

/** L'image d'une page suit le doigt à un quart de sa course : elle semble plus loin que le texte. */
function Page({ index, place, width, children }: { index: number; place: SharedValue<number>; width: number; children: (artStyle: object) => ReactElement }) {
  const still = useReducedMotion();
  const style = useAnimatedStyle(() => {
    const away = Math.min(1, Math.max(-1, place.value - index));
    return { transform: [{ translateX: still ? 0 : away * width * 0.26 }, { scale: OVER }] };
  }, [width, index]);
  return <View style={{ width, overflow: "hidden" }}>{children(style)}</View>;
}

const st = StyleSheet.create({ resting: { transform: [{ translateX: 0 }, { scale: OVER }] } });
