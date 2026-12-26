/** Où se tient le mini-lecteur, dit en coordonnées d'écran : « À l'écoute » en part et y revient. */

import { useRef, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { measureOnStage } from "@/kit/navigation/stageFrame";

export interface MiniRect { x: number; y: number; width: number; height: number }

export function MiniProbe({ onRect, children }: { onRect: (rect: MiniRect) => void; children: ReactNode }) {
  const view = useRef<View>(null);
  const measure = () => {
    const rect = measureOnStage(view.current);
    if (rect) onRect({ x: rect.x, y: rect.y, width: rect.w, height: rect.h });
  };
  return <View ref={view} collapsable={false} style={styles.fill} onLayout={measure}>{children}</View>;
}

const styles = StyleSheet.create({ fill: { flex: 1 } });
