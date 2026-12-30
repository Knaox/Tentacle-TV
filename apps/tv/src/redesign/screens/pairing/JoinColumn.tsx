import type { ReactNode } from "react";
import { StyleSheet, View } from "react-native";

/**
 * La colonne de gauche du jumelage, en face de la mascotte : centrée dans la
 * hauteur, sous la croix quand l'étape en a une (`bare` : elle n'en a pas).
 */
export const JOIN_LEFT = 112;
export const JOIN_WIDTH = 940;
/** Le bas de la croix, son libellé compris. */
const BELOW_CROSS = 158;

export function JoinColumn({ bare = false, children }: { bare?: boolean; children: ReactNode }) {
  return <View pointerEvents="box-none" style={[styles.column, { top: bare ? 0 : BELOW_CROSS }]}>{children}</View>;
}

const styles = StyleSheet.create({
  column: { position: "absolute", left: JOIN_LEFT, bottom: 40, width: JOIN_WIDTH, justifyContent: "center" },
});
