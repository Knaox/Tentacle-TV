import { memo, useCallback, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import Animated, { useAnimatedStyle } from "react-native-reanimated";
import { SHEET_ACTIONS_GROUP, sheetActionKey } from "@tentacle-tv/tv-core";
import { BrandPill } from "../../brand/BrandPill";
import { FocusGroup } from "../../focus/FocusGroup";
import { useForcedFocusKey } from "../../focus/focusPreview";
import { FocusTarget } from "../../focus/FocusTarget";
import { useFocusProgress } from "../../focus/useFocusProgress";
import { SIDE_PANEL_INNER } from "../../panel/SidePanel";
import { focusScale } from "../../render/focusScale";
import { FOCUS_INK, FOCUS_WHITE } from "../../skin/skin";
import { useSkin } from "../../skin/SkinProvider";
import { colors, fonts, text } from "../../theme/tokens";
import { SheetGlyph } from "./SheetGlyph";
import type { SheetActionKind, SheetActionModel } from "./sheetTypes";

/**
 * Les gestes du volet, sous la note, dans l'ordre du modèle partagé : la
 * lecture (ou « Demander ») en tête, Ma liste → favori → vu (l'ordre de
 * l'épingle des cartes), puis les extras. Des ronds sur UNE ligne — GAUCHE /
 * DROITE, comme avant le volet —, et sous eux, en grand, ce que fait
 * celui qui a le focus : un rond seul ne le dit pas, à trois mètres. Sans le
 * focus, la ligne dit le premier.
 *
 * - La lecture et « Demander » portent le DÉGRADÉ, et le cadre blanc au focus
 *   (`BrandPill`) ;
 * - une bascule POSÉE prend la couleur vive et son glyphe se remplit ;
 * - au focus, le rond devient BLANC, glyphe sombre.
 *
 * Focus (câblage) : groupe `sheet:actions`, gestes `sheet:action:<kind>`.
 */

/** Le plus grand rond : six tiennent sur la ligne ; au-delà, ils se resserrent. */
const MAX_SIZE = 92;
const GAP = 12;
const GLYPH = 0.44;
const LIFT = focusScale(1.06) - 1;
/** Le retrait de la ligne : le cadre blanc de la lecture en déborde. */
const PAD = 20;

/** Le diamètre des ronds, pour que tous tiennent sur la ligne du volet. */
function sizeOf(count: number): number {
  return Math.min(MAX_SIZE, Math.floor((SIDE_PANEL_INNER - 2 * PAD - GAP * (count - 1)) / Math.max(1, count)));
}

export const SheetPictos = memo(function SheetPictos({ actions, onAction }: {
  actions: SheetActionModel[];
  onAction?: (kind: SheetActionKind) => void;
}) {
  const skin = useSkin();
  const forced = useForcedFocusKey();
  const [native, setNative] = useState<SheetActionKind | null>(null);
  const onFocus = useCallback((kind: SheetActionKind, focused: boolean) => {
    setNative((now) => (focused ? kind : now === kind ? null : now));
  }, []);
  const aimed = forced !== null ? actions.find((action) => sheetActionKey(action.kind) === forced)?.kind ?? null : native;
  const size = sizeOf(actions.length);
  const said = actions.find((action) => action.kind === aimed) ?? actions[0];
  return (
    <View style={styles.block}>
      <FocusGroup focusKey={SHEET_ACTIONS_GROUP} style={styles.row}>
        {actions.map((action) => (
          <SheetPicto
            key={action.kind}
            action={action}
            size={size}
            focusKey={sheetActionKey(action.kind)}
            onPress={onAction ? () => onAction(action.kind) : undefined}
            onFocus={onFocus}
          />
        ))}
      </FocusGroup>
      <View style={styles.said}>
        <Text style={[text.d3, styles.label, { color: aimed ? skin.ink : skin.ink3 }]} numberOfLines={1} adjustsFontSizeToFit minimumFontScale={0.6}>{said.label}</Text>
        {said.detail ? <Text style={[styles.detail, { color: skin.ink3 }]} numberOfLines={1}>{said.detail}</Text> : null}
      </View>
    </View>
  );
});

const SheetPicto = memo(function SheetPicto({ action, size, focusKey, onPress, onFocus }: {
  action: SheetActionModel;
  size: number;
  focusKey: string;
  onPress?: () => void;
  onFocus: (kind: SheetActionKind, focused: boolean) => void;
}) {
  const { kind } = action;
  const onFocusChange = useCallback((focused: boolean) => onFocus(kind, focused), [onFocus, kind]);
  return (
    <FocusTarget
      focusKey={focusKey}
      onPress={onPress}
      onFocusChange={onFocusChange}
      accessibilityLabel={action.detail ? `${action.label}, ${action.detail}` : action.label}
    >
      {(focused) => <Picto action={action} size={size} focused={focused} />}
    </FocusTarget>
  );
});

function Picto({ action, size, focused }: { action: SheetActionModel; size: number; focused: boolean }) {
  const skin = useSkin();
  const p = useFocusProgress(focused);
  const lift = useAnimatedStyle(() => ({ transform: [{ scale: 1 + LIFT * p.value }] }));
  const face = { width: size, height: size };
  const glyph = Math.round(size * GLYPH);
  if (action.kind === "play" || action.kind === "request") {
    return (
      <Animated.View style={lift}>
        <BrandPill progress={p} radius={size / 2}>
          <View style={[styles.face, face]}><SheetGlyph kind={action.kind} color={colors.onPlay} size={glyph} /></View>
        </BrandPill>
      </Animated.View>
    );
  }
  const color = focused ? FOCUS_INK : action.active ? skin.key : skin.ink;
  return (
    <Animated.View style={[styles.face, face, { borderRadius: size / 2, backgroundColor: focused ? FOCUS_WHITE : skin.fill2 }, lift]}>
      <SheetGlyph kind={action.kind} active={action.active} color={color} size={glyph} />
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  block: { gap: 26 },
  row: { flexDirection: "row", gap: GAP, paddingHorizontal: PAD },
  face: { alignItems: "center", justifyContent: "center" },
  // Une ligne, toujours là : le libellé change sous les ronds sans rien déplacer.
  said: { flexDirection: "row", alignItems: "center", gap: 18, paddingHorizontal: PAD, height: 56 },
  label: { flexShrink: 1 },
  detail: { ...fonts.semibold, fontSize: 27, fontVariant: ["tabular-nums"] },
});
