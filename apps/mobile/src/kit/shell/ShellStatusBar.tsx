/**
 * L'heure et la batterie du téléphone. En clair, elles sont blanches sur l'image d'un écran et passent à l'encre
 * quand sa page arrive dessous. En sombre, toujours blanches.
 */
import { StatusBar } from "expo-status-bar";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useTheme } from "@/theme";
import { NavigationInk } from "./NavigationInk";
import { useInkOver, useWatchedPage } from "./pageUnder";

export function ShellStatusBar() {
  const theme = useTheme();
  const ink = useInkOver(useWatchedPage(), useSafeAreaInsets().top / 2);
  return (
    <>
      <StatusBar style={ink === "light" ? "light" : theme.statusBarStyle} />
      <NavigationInk ink={theme.statusBarStyle === "dark" ? "dark" : "light"} />
    </>
  );
}
