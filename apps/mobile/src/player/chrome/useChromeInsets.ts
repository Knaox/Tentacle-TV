import { Platform, useWindowDimensions } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { TABLET_MIN_WIDTH } from "@/theme";
import { chromeInsets, type SafeInsets } from "./chromeInsets";
import { useStableInsets } from "./useStableInsets";

/** Les marges des commandes du lecteur pour l'appareil et l'orientation du moment (`chromeInsets`). */
export function useChromeInsets(): SafeInsets {
  const { width, height } = useWindowDimensions();
  const insets = useSafeAreaInsets();
  const stable = useStableInsets();
  return chromeInsets({
    os: Platform.OS,
    isTablet: Math.min(width, height) >= TABLET_MIN_WIDTH,
    landscape: width > height,
    // Android : ses boutons de navigation s'en vont aussi avec les commandes ; elles ne doivent pas bouger en s'effaçant.
    insets: Platform.OS === "ios" ? insets : stable,
    stableTop: stable.top,
  });
}
