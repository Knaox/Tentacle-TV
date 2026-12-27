import { useMemo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { EdgeKeyboardArea } from "@/components/ui/EdgeKeyboardArea";
import { useKitSize } from "@/kit";
import { filmHeight, groupPanelLayout, OVER_WIDTH, SIDE_WIDTH } from "./groupPanelLayout";
import { RoomPanel } from "./RoomPanel";
import type { RoomChrome } from "./useRoomChrome";

/** La place qu'il reste au film quand le panneau est à côté ou dessous ; `null` : tout l'écran. */
export function useFilmPlace(open: boolean): { width: number; height: number } | null {
  const { pad, width, height } = useKitSize();
  const { top, right } = useSafeAreaInsets();
  return useMemo(() => {
    const layout = groupPanelLayout(width, height, pad);
    if (!open || layout === "over") return null;
    return layout === "below" ? { width, height: filmHeight(width, height) + top } : { width: width - SIDE_WIDTH - right, height };
  }, [open, pad, width, height, top, right]);
}

/**
 * LE CADRE DU FILM pendant une soirée : l'image, et le panneau du groupe à sa place (`groupPanelLayout`). Ni l'un ni l'autre ne
 * change de parent quand le téléphone tourne ou que le panneau s'ouvre : le film ne se recharge pas, le clavier et le message en
 * cours restent. Le panneau descend jusqu'au bord de l'écran et se replie au-dessus du clavier (`EdgeKeyboardArea`), sur
 * Android compris juste après une rotation.
 */
export function RoomFrame({ chrome, children }: { chrome: RoomChrome; children: ReactNode }) {
  const { pad, width, height } = useKitSize();
  const insets = useSafeAreaInsets();
  const { open } = chrome;
  const layout = groupPanelLayout(width, height, pad);
  const below = open && layout === "below";
  const film = useMemo(() => (below ? { height: filmHeight(width, height) + insets.top } : st.film), [below, width, height, insets.top]);
  const place = layout === "below" ? st.below
    : layout === "side" ? { width: SIDE_WIDTH + insets.right }
    : [st.over, { width: OVER_WIDTH + insets.right }];
  return (
    <View style={[st.root, below && st.column]}>
      <View style={film}>{children}</View>
      {open ? (
        <EdgeKeyboardArea style={place}>
          <RoomPanel chrome={chrome} layout={layout} edges={{ top: insets.top, right: insets.right, bottom: insets.bottom }} />
        </EdgeKeyboardArea>
      ) : null}
    </View>
  );
}

const st = StyleSheet.create({
  root: { flex: 1, flexDirection: "row", backgroundColor: "#000" },
  column: { flexDirection: "column" },
  film: { flex: 1 },
  below: { flex: 1 },
  over: { position: "absolute", top: 0, right: 0, bottom: 0 },
});
