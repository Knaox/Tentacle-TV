/** Où se tient le mini-lecteur, dit en coordonnées d'écran : « À l'écoute » en part et y revient. */

import { useRef, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";

export interface MiniRect { x: number; y: number; width: number; height: number }

export function MiniProbe({ onRect, children }: { onRect: (rect: MiniRect) => void; children: ReactNode }) {
  const view = useRef<View>(null);
  const measure = () => view.current?.measureInWindow((x, y, width, height) => onRect({ x, y, width, height }));
  return <View ref={view} collapsable={false} style={styles.fill} onLayout={measure}>{children}</View>;
}

const styles = StyleSheet.create({ fill: { flex: 1 } });
