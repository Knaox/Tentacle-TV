import { TVFocusGuideView } from "react-native";
import type { EntryGuideViewProps } from "./entryGuideTypes";

/** La vue d'un guide d'entrée (`entryGuide`). Android TV a la sienne (`entryGuideView.android.tsx`) : son guide se commande. */
export function EntryGuideView({ handle: _, ...props }: EntryGuideViewProps) {
  return <TVFocusGuideView {...props} />;
}
