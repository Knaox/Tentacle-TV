import type { ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { RiseGroup } from "../../motion/rise";

/** La colonne de gauche du jumelage, en face de la mascotte, centrée dans la hauteur ; ses morceaux montent à l'arrivée. */
export const JOIN_LEFT = 112;
export const JOIN_WIDTH = 976;

export function JoinColumn({ children }: { children: ReactNode }) {
  return <View pointerEvents="box-none" style={styles.column}><RiseGroup>{children}</RiseGroup></View>;
}

const styles = StyleSheet.create({
  column: { position: "absolute", left: JOIN_LEFT, top: 0, bottom: 0, width: JOIN_WIDTH, justifyContent: "center" },
});
