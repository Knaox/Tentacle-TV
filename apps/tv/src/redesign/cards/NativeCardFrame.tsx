import { StyleSheet, View } from "react-native";
import { FocusFace } from "../focus/FocusFace";
import { CornerCover } from "../render/CornerCover";
import { useSkin } from "../skin/SkinProvider";
import type { CardFrameProps } from "./CardFrame";

/**
 * Le cadre d'une carte sur Android TV (`CardFrame`, là où le natif trace le focus :
 * `focus/nativeRing`) : une seule vue, sans valeur animée. Rien ne grossit, aucune
 * lumière ne passe (artefact « Mue TV ») ; `focused` ne sert donc qu'à ce qui se
 * monte au focus (`focusLayer`).
 */
export function NativeCardFrame({ width, height, radius, focused, focusLayer, bare = false, clip = true, ground, children }: CardFrameProps) {
  const { bg2 } = useSkin();
  const inside = (
    <>
      {children}
      {focused ? focusLayer : null}
    </>
  );
  return (
    <FocusFace width={width} height={height} radius={ground === undefined ? radius : 0} ringRadius={radius} color={bare ? undefined : bg2}>
      {clip && ground === undefined ? <View style={[StyleSheet.absoluteFill, styles.clip, { borderRadius: radius }]}>{inside}</View> : inside}
      {ground !== undefined ? <CornerCover radius={radius} color={ground} /> : null}
    </FocusFace>
  );
}

const styles = StyleSheet.create({
  clip: { overflow: "hidden" },
});
