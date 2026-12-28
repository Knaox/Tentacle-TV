/**
 * Les pages, muettes pour TalkBack tant qu'une fenêtre les couvre : une feuille, un menu, « Qui regarde ? », le premier
 * lancement. VoiceOver le fait seul (`accessibilityViewIsModal`) ; Android continue de lire ce qui est dessous.
 */
import { useEffect, useSyncExternalStore, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useSheets } from "./sheet/sheetStore";

let windows = 0;
const listeners = new Set<() => void>();
const move = (by: number) => { windows += by; listeners.forEach((notify) => notify()); };
const subscribe = (notify: () => void) => { listeners.add(notify); return () => { listeners.delete(notify); }; };
const covered = () => windows > 0;

/** À monter dans une fenêtre plein écran posée par-dessus la pile. */
export function CoversPages(): null {
  useEffect(() => { move(1); return () => move(-1); }, []);
  return null;
}

/** `collapsable` : la vue existe toujours ; l'ajouter au moment où une feuille s'ouvre redéposerait toutes les pages. */
export function PagesUnder({ children, sheets = false }: { children: ReactNode; sheets?: boolean }) {
  const window = useSyncExternalStore(subscribe, covered, covered);
  const sheet = useSheets().some(({ visible }) => visible);
  const quiet = window || (sheets && sheet);
  return (
    <View style={StyleSheet.absoluteFill} pointerEvents="box-none" collapsable={false} importantForAccessibility={quiet ? "no-hide-descendants" : "auto"}>
      {children}
    </View>
  );
}
