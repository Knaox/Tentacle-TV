/** Ce qui défile dans une feuille : arrivé en haut, le doigt reprend la feuille elle-même. */
import { createContext, useContext, type ReactNode } from "react";
import { StyleSheet, type StyleProp, type ViewStyle } from "react-native";
import Animated, { useAnimatedScrollHandler, useSharedValue, type SharedValue } from "react-native-reanimated";
import { Gutter } from "../../theme";

export const SheetScrollContext = createContext<{ scrollTop: SharedValue<number>; held: SharedValue<boolean> } | null>(null);

/** Pour une liste à soi (`Animated.FlatList`) : son `onScroll`. */
export function useSheetScroll() {
  const context = useContext(SheetScrollContext);
  const own = useSharedValue(0);
  const scrollTop = context?.scrollTop ?? own;
  return useAnimatedScrollHandler({ onScroll: (event) => { scrollTop.value = event.contentOffset.y; } });
}

export function SheetScroll({ children, style, contentContainerStyle }: {
  children: ReactNode; style?: StyleProp<ViewStyle>; contentContainerStyle?: StyleProp<ViewStyle>;
}) {
  const onScroll = useSheetScroll();
  return (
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
