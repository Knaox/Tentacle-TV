/**
 * Où passe un avis : jamais sur une commande. Il descend SOUS l'en-tête (le commutateur, la cloche, le bouton
 * de retour restent libres), loin de la barre et du mini-lecteur, et ne prend jamais le doigt. Une feuille
 * ouverte occupe le bas : l'avis monte alors tout en haut, où plus rien ne se touche.
 */
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { StyleSheet, View } from "react-native";
import Animated, { FadeIn, FadeOut, Keyframe } from "react-native-reanimated";
import { Notice } from "../components/Message";
import { EASE, TIME, useCalm } from "../motion";
import { useKitSize } from "../theme";
import { useSheetOpen } from "./sheet/sheetStore";
import { useToast } from "./toastStore";
import { headerFootprint } from "./useShellInsets";

const GAP = 6;

/** Le haut du couloir des avis : celui des avis brefs comme des avertissements à boutons. */
export function useToastTop(): number {
  const safe = useSafeAreaInsets();
  const { pad } = useKitSize();
  const sheet = useSheetOpen();
  return sheet ? Math.max(safe.top, 8) + GAP : headerFootprint(safe.top, pad) + GAP;
}

const ARRIVE = new Keyframe({
  from: { opacity: 0, transform: [{ translateY: -26 }, { scale: 0.92 }] },
  to: { opacity: 1, transform: [{ translateY: 0 }, { scale: 1 }], easing: EASE },
}).duration(TIME.fold);
const LEAVE = new Keyframe({
  from: { opacity: 1, transform: [{ translateY: 0 }, { scale: 1 }] },
  to: { opacity: 0, transform: [{ translateY: -18 }, { scale: 0.96 }], easing: EASE },
}).duration(TIME.exit);

export function ToastLane({ left }: { left: number }) {
  const live = useToast();
  const top = useToastTop();
  const calm = useCalm();
  return (
    <View pointerEvents="none" style={[st.lane, { top, left }]}>
      {live ? (
        <Animated.View key={live.id} entering={calm ? FadeIn.duration(TIME.fade) : ARRIVE} exiting={calm ? FadeOut.duration(TIME.fade) : LEAVE}>
          <Notice text={live.text} icon={live.icon} />
        </Animated.View>
      ) : null}
    </View>
  );
}

const st = StyleSheet.create({
  lane: { position: "absolute", right: 0, alignItems: "center", paddingHorizontal: 16 },
});
