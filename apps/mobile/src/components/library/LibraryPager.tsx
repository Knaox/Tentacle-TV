/**
 * D'UNE BIBLIOTHÈQUE À L'AUTRE : on glisse le mur de côté, n'importe où, ou l'on touche un nom. Une seule est montée ; ses
 * voisines montrent la forme de leur mur, et prennent vie une fois posées, là où on les avait laissées.
 */
import { useCallback, useEffect, useMemo, useRef } from "react";
import { StyleSheet, View, type NativeScrollEvent, type NativeSyntheticEvent } from "react-native";
import Animated, { useAnimatedScrollHandler, useAnimatedStyle, useDerivedValue, useSharedValue } from "react-native-reanimated";
import { PAD_HEAD } from "@/components/catalog/WallScroll";
import { SkinProvider, useContentWidth, useGrid, useGutters, useKitSize, useSkin } from "@/kit";
import { timeTo } from "@/kit/motion";
import { useShellInsets } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import { LibraryNames, NAMES_HEIGHT, type LibraryChoice } from "./LibraryNames";
import { LIBRARY_HEAD, LibraryView } from "./LibraryView";
import { layoutNames } from "./names";

interface LibraryPagerProps {
  libraries: readonly LibraryChoice[];
  chosen: number;
  onPick: (index: number) => void;
}

export function LibraryPager(props: LibraryPagerProps) {
  return <SkinProvider><Pages {...props} /></SkinProvider>;
}

/** La ligne des noms met ce temps à rejoindre une bibliothèque lointaine. */
const FAR_MS = 320;

function Pages({ libraries, chosen, onPick }: LibraryPagerProps) {
  const { width, unit, pad } = useKitSize();
  const { styles } = useSkin();
  const insets = useShellInsets();
  const margins = useGutters();
  const room = useContentWidth();
  const pages = useRef<Animated.ScrollView>(null);
  const place = useSharedValue(chosen);
  // Un saut lointain : la page y est d'un coup, la ligne des noms y glisse.
  const jumping = useSharedValue(false);
  const headY = useSharedValue(0);
  const slide = useDerivedValue(() => (jumping.value ? 0 : (place.value - chosen) * width), [chosen, width]);
  const line = useMemo(() => layoutNames(libraries.map((one) => one.name), room, Math.min(unit, 1.15)), [libraries, room, unit]);
  const several = libraries.length > 1;

  const onScroll = useAnimatedScrollHandler((event) => { if (!jumping.value) place.value = event.contentOffset.x / width; }, [width]);
  const settle = useCallback((event: NativeSyntheticEvent<NativeScrollEvent>) => {
    const index = Math.min(libraries.length - 1, Math.max(0, Math.round(event.nativeEvent.contentOffset.x / width)));
    if (index === chosen) return;
    haptic("select");
    onPick(index);
  }, [libraries.length, width, chosen, onPick]);
  const pick = useCallback((index: number) => {
    if (index === chosen) return;
    haptic("select");
    if (Math.abs(index - chosen) === 1) {
      pages.current?.scrollTo({ x: index * width, animated: true });
      return;
    }
    jumping.value = true;
    place.value = timeTo(index, FAR_MS, () => { "worklet"; jumping.value = false; });
    pages.current?.scrollTo({ x: index * width, animated: false });
    onPick(index);
  }, [chosen, width, onPick, place, jumping]);
  // La tablette tourne, une bibliothèque s'ajoute : la choisie reste devant.
  useEffect(() => { pages.current?.scrollTo({ x: chosen * width, animated: false }); }, [width, libraries]); // eslint-disable-line react-hooks/exhaustive-deps -- `chosen` ne ramène pas la page qu'on vient de glisser

  // Les noms montent avec la page ouverte, et reviennent à mesure que sa voisine arrive.
  const names = useAnimatedStyle(() => {
    const away = Math.min(1, Math.abs(place.value - chosen));
    return { transform: [{ translateY: -Math.min(headY.value, GONE) * (1 - away) }] };
  }, [chosen]);
  return (
    <Animated.View style={[StyleSheet.absoluteFill, styles.fill.bg]}>
      <Animated.ScrollView
        ref={pages} horizontal pagingEnabled scrollEnabled={several} bounces={several} directionalLockEnabled overScrollMode="never" showsHorizontalScrollIndicator={false}
        scrollEventThrottle={8} onScroll={onScroll} onMomentumScrollEnd={settle} contentOffset={{ x: chosen * width, y: 0 }} style={StyleSheet.absoluteFill}
      >
        {libraries.map((library, i) => (
          <View key={library.id} style={[{ width }, i === chosen && st.front]}>
            {i === chosen ? <LibraryView library={library} headY={headY} slide={slide} remember /> : Math.abs(i - chosen) === 1 ? <Outline top={insets.top + (pad ? PAD_HEAD : 0) + LIBRARY_HEAD} /> : null}
          </View>
        ))}
      </Animated.ScrollView>
      <Animated.View pointerEvents="box-none" style={[st.names, { top: insets.top + (pad ? PAD_HEAD : 0) }, names]}>
        <LibraryNames libraries={libraries} line={line} place={place} chosen={chosen} margins={margins} onPick={pick} />
      </Animated.View>
    </Animated.View>
  );
}

/** Une fois montés d'autant, les noms sont sous l'en-tête. */
const GONE = 220;
const ROWS = [0, 1, 2, 3];

/** La forme d'un mur, immobile : ce qu'on voit d'une bibliothèque tant qu'elle n'est pas posée. */
function Outline({ top }: { top: number }) {
  const { styles } = useSkin();
  const { left } = useGutters();
  const grid = useGrid();
  return (
    <View pointerEvents="none" style={[st.outline, { top, left, columnGap: grid.gap, rowGap: grid.rowGap }]}>
      {ROWS.flatMap((row) => Array.from({ length: grid.columns }, (_, i) => (
        <Animated.View key={`${row}:${i}`} style={[st.blank, { width: grid.cell, height: grid.cell * 1.5 }, styles.fill.fill2]} />
      )))}
    </View>
  );
}

const st = StyleSheet.create({
  front: { zIndex: 1 },
  names: { position: "absolute", left: 0, right: 0, height: NAMES_HEIGHT },
  outline: { position: "absolute", right: 0, flexDirection: "row", flexWrap: "wrap" },
  blank: { borderRadius: 14 },
});
