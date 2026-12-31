import type { ReactNode, Ref } from "react";
import type { StyleProp, View, ViewProps, ViewStyle } from "react-native";

/** Ce qu'un guide d'entrée sait faire sans attendre un rendu : viser ces vues, ou plus aucune (Android TV). */
export interface GuideHandle {
  aim(targets: View[]): void;
}

/** La vue d'un guide d'entrée (`entryGuide`), une par plateforme : `entryGuideView`. */
export interface EntryGuideViewProps {
  handle: Ref<GuideHandle>;
  destinations: View[];
  focusable?: boolean;
  trapFocusLeft?: boolean;
  trapFocusRight?: boolean;
  style?: StyleProp<ViewStyle>;
  pointerEvents?: ViewProps["pointerEvents"];
  children?: ReactNode;
}
