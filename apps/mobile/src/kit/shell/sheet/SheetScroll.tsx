/** Ce qui défile dans une feuille : arrivé en haut, le doigt reprend la feuille elle-même. */
import { createContext, useContext, useMemo, type ReactElement, type ReactNode } from "react";
import { StyleSheet, type StyleProp, type ViewStyle } from "react-native";
import { Gesture, GestureDetector, type PanGesture } from "react-native-gesture-handler";
import Animated, { useAnimatedScrollHandler, useSharedValue, type SharedValue } from "react-native-reanimated";
import { afterDraw } from "../../motion/afterDraw";
import { Gutter } from "../../theme";

export const SheetScrollContext = createContext<{
  scrollTop: SharedValue<number>;
  /** Le geste de la feuille : ce qui défile attend qu'il ait décidé. */
  drag: PanGesture;
} | null>(null);

/** Pour une liste à soi (`Animated.FlatList`) : son `onScroll`. */
export function useSheetScroll() {
  const context = useContext(SheetScrollContext);
  const own = useSharedValue(0);
  const scrollTop = context?.scrollTop ?? own;
  return useAnimatedScrollHandler({
    onScroll: (event) => {
      const y = event.contentOffset.y;
      afterDraw(() => { scrollTop.value = y; });
    },
  });
}

/** Autour d'une liste à soi dans une feuille : la feuille décide d'abord si elle prend le doigt. */
export function SheetGuard({ children }: { children: ReactElement }) {
  const drag = useContext(SheetScrollContext)?.drag;
  const native = useMemo(() => {
    const gesture = Gesture.Native();
    return drag ? gesture.requireExternalGestureToFail(drag) : gesture;
  }, [drag]);
  return <GestureDetector gesture={native}>{children}</GestureDetector>;
}

export function SheetScroll({ children, style, contentContainerStyle }: {
  children: ReactNode; style?: StyleProp<ViewStyle>; contentContainerStyle?: StyleProp<ViewStyle>;
}) {
  const onScroll = useSheetScroll();
  return (
    <SheetGuard>
    <Animated.ScrollView
      onScroll={onScroll}
      scrollEventThrottle={1}
      bounces={false}
      overScrollMode="never"
      showsVerticalScrollIndicator={false}
      keyboardShouldPersistTaps="handled"
      style={[st.scroll, style]}
      contentContainerStyle={[st.content, contentContainerStyle]}
    >
      <Gutter>{children}</Gutter>
    </Animated.ScrollView>
    </SheetGuard>
  );
}

/** Le contenu d'une feuille courte : il ne défile pas. */
export function SheetBody({ children }: { children: ReactNode }) {
  return <Gutter style={st.content}>{children}</Gutter>;
}

const st = StyleSheet.create({
  scroll: { flexShrink: 1 },
  content: { paddingTop: 14, paddingBottom: 26 },
});
