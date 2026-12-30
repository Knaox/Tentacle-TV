import { memo, useCallback } from "react";
import { StyleSheet, Text, View } from "react-native";
import { heroStripKey } from "@tentacle-tv/tv-core";
import { CardFrame } from "../cards/CardFrame";
import { CardPicture } from "../cards/CardPicture";
import { CardShell } from "../cards/CardShell";
import { useCardFocused } from "../cards/useCardFocused";
import { ProgressBar } from "../controls/ProgressBar";
import { Rise, RiseGroup } from "../motion/rise";
import { useSkin } from "../skin/SkinProvider";
import { fonts } from "../theme/tokens";
import type { HeroStripItem } from "./heroTypes";
import { STRIP } from "./sceneLayout";
import { SCENE_TEXT_PARTS } from "./SceneText";

/**
 * La BANDE au bas de la scène (artefact « Mue TV », `.stl`) : cinq vignettes au
 * plus, leur nom et ce qu'il en reste. Chacune est une cible, comme une carte
 * (`CardShell`) : la scène montre celle qui a le focus (tv-core
 * `hero/heroStrip.ts`), OK la lance, OK maintenu ouvre ses options. Quand la page
 * arrive, elles montent l'une après l'autre, à la suite du texte (Apple TV).
 */
export interface SceneStripProps {
  items: readonly HeroStripItem[];
  onPress?: (index: number) => void;
  onLongPress?: (index: number) => void;
  /** Une vignette prend le focus. */
  onFocus?: (focusKey: string) => void;
}

export const SceneStrip = memo(function SceneStrip({ items, onPress, onLongPress, onFocus }: SceneStripProps) {
  return (
    <RiseGroup>
      <View style={styles.line}>
        {items.map((item, index) => (
          <Rise key={item.id} index={SCENE_TEXT_PARTS + index}>
            <Tile item={item} index={index} onPress={onPress} onLongPress={onLongPress} onFocus={onFocus} />
          </Rise>
        ))}
      </View>
    </RiseGroup>
  );
});

const Tile = memo(function Tile({ item, index, onPress, onLongPress, onFocus }: Omit<SceneStripProps, "items"> & { item: HeroStripItem; index: number }) {
  const { ink, ink3 } = useSkin();
  const focusKey = heroStripKey(index);
  const onFocusChange = useCallback((focused: boolean) => {
    if (focused) onFocus?.(focusKey);
  }, [onFocus, focusKey]);
  const { focused, onTargetFocusChange } = useCardFocused(focusKey, onFocusChange);
  const press = useCallback(() => onPress?.(index), [onPress, index]);
  const longPress = useCallback(() => onLongPress?.(index), [onLongPress, index]);
  return (
    <CardShell
      focusKey={focusKey}
      width={STRIP.width}
      frameHeight={STRIP.height}
      front={focused}
      onPress={onPress ? press : undefined}
      onLongPress={onLongPress ? longPress : undefined}
      onTargetFocusChange={onTargetFocusChange}
      accessibilityLabel={[item.title, item.note].filter(Boolean).join(", ")}
      flightUri={item.imageUri}
      frame={
        <CardFrame width={STRIP.width} height={STRIP.height} radius={STRIP.radius} focused={focused} clip={false}>
          {item.imageUri ? <CardPicture uri={item.imageUri} radius={STRIP.radius} /> : null}
          {item.progress !== undefined ? <ProgressBar value={item.progress} style={styles.bar} /> : null}
        </CardFrame>
      }
    >
      <View style={styles.label}>
        <Text style={[styles.title, { color: ink }]} numberOfLines={1}>{item.title}</Text>
        {item.note ? <Text style={[styles.note, { color: ink3 }]} numberOfLines={1}>{item.note}</Text> : null}
      </View>
    </CardShell>
  );
});

const styles = StyleSheet.create({
  line: { flexDirection: "row", gap: STRIP.gap },
  bar: { position: "absolute", left: STRIP.barInset, right: STRIP.barInset, bottom: STRIP.barInset },
  label: { flexDirection: "row", justifyContent: "space-between", gap: 12, marginTop: STRIP.labelGap, height: STRIP.labelHeight },
  title: { ...fonts.semibold, fontSize: 24, lineHeight: STRIP.labelHeight, flexShrink: 1 },
  note: { ...fonts.semibold, fontSize: 24, lineHeight: STRIP.labelHeight, fontVariant: ["tabular-nums"], textAlign: "right" },
});
