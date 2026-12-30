import type { ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { FocusGroup } from "../../focus/FocusGroup";
import { NEUTRAL_SKIN } from "../../skin/skin";
import { SkinProvider, useSkinColors } from "../../skin/SkinProvider";

/**
 * Ce qui couvre TOUT l'écran tant que la panne dure (serveur injoignable,
 * compte bloqué, base qui change) : un fond plein, la marque à demi-voix, posé
 * d'un coup — l'écran d'en dessous reste monté, un fondu les composerait tous
 * les deux. `focusKey` : le groupe où l'intégration retient le focus ; sans lui,
 * rien n'est focalisable.
 */
export function BlockingPage({ focusKey, children }: { focusKey?: string; children: ReactNode }) {
  const { bg } = useSkinColors(NEUTRAL_SKIN);
  return (
    <SkinProvider skin={NEUTRAL_SKIN}>
      <View style={[styles.page, { backgroundColor: bg }]}>
        {focusKey ? <FocusGroup focusKey={focusKey} style={StyleSheet.absoluteFill}>{children}</FocusGroup> : <View style={StyleSheet.absoluteFill}>{children}</View>}
      </View>
    </SkinProvider>
  );
}

const styles = StyleSheet.create({
  page: { ...StyleSheet.absoluteFillObject, zIndex: 1000 },
});
