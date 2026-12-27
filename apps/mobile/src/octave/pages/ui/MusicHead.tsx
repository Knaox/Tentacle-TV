/**
 * Octave (mobile) — l'en-tête d'une RACINE du mode, au téléphone : films ou musique à gauche, le compte à droite, et entre les deux le
 * nom de la page quand son grand titre est passé dessous. Sur tablette, tout cela est dans la colonne : il ne reste que le voile.
 */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { Txt, useKitSize } from "@/kit";
import { clamp } from "@/kit/motion";
import { HeaderVeil } from "@/kit/shell/HeaderVeil";
import { ModeSwitch } from "@/kit/shell/ModeSwitch";
import { useOwnPage } from "@/kit/shell/pageUnder";
import { HEADER, headerFootprint } from "@/kit/shell/useShellInsets";
import { OctaveAccountButton } from "../../account/OctaveAccountButton";
import type { OctavePageScroll } from "../../layout/useOctavePageScroll";

export const MusicHead = memo(function MusicHead({ page: { scrollY }, title }: { page: OctavePageScroll; title: string }) {
  const { pad } = useKitSize();
  const { edge } = useOwnPage();
  const height = headerFootprint(useSafeAreaInsets().top, false);
  const name = useAnimatedStyle(() => ({ opacity: clamp((scrollY.value - NAME_AT) / 30) }));
  return (
    <>
      <HeaderVeil page={{ scrollY, edge }} />
      {pad ? null : (
        <View pointerEvents="box-none" style={[st.row, { top: height - HEADER.height - HEADER.foot }]}>
          <ModeSwitch mode="music" />
          <View pointerEvents="box-none" style={st.middle}>
            <Animated.View pointerEvents="none" style={name} accessibilityElementsHidden importantForAccessibility="no-hide-descendants"><Txt kind="strong" lines={1} center>{title}</Txt></Animated.View>
          </View>
          <OctaveAccountButton />
        </View>
      )}
    </>
  );
});

/** Le grand titre est passé sous l'en-tête. */
const NAME_AT = 56;

const st = StyleSheet.create({
  row: { position: "absolute", left: 16, right: 16, zIndex: 21, height: HEADER.height, flexDirection: "row", alignItems: "center", gap: 12 },
  middle: { flex: 1, minWidth: 0 },
});
