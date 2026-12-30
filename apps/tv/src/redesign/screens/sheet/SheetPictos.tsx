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
import { colors, fonts } from "../../theme/tokens";
import { SheetGlyph } from "./SheetGlyph";
import type { SheetActionKind, SheetActionModel } from "./sheetTypes";

/**
 * Les gestes du volet, sous la note, dans l'ordre du modèle partagé : la
 * lecture (ou « Demander ») en tête, Ma liste → favori → vu (l'ordre de
 * l'épingle des cartes), puis les extras. Des ronds sur UNE ligne — GAUCHE /
 * DROITE, comme avant le volet —, et sous eux, en toutes lettres, ce que fait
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

const SIZE = 76;
const GLYPH = 34;
const LIFT = focusScale(1.06) - 1;
/** Le retrait de la ligne : le cadre blanc de la lecture en déborde. */
const PAD = 20;

/** L'écart entre les ronds : seize points, moins si le compte ne tient pas dans le volet. */
function gapOf(count: number): number {
  return Math.min(16, Math.floor((SIDE_PANEL_INNER - 2 * PAD - count * SIZE) / Math.max(1, count - 1)));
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
  const said = actions.find((action) => action.kind === aimed) ?? actions[0];
  return (
    <View style={styles.block}>
      <FocusGroup focusKey={SHEET_ACTIONS_GROUP} style={[styles.row, { gap: gapOf(actions.length) }]}>
        {actions.map((action) => (
          <SheetPicto
            key={action.kind}
            action={action}
            focusKey={sheetActionKey(action.kind)}
            onPress={onAction ? () => onAction(action.kind) : undefined}
            onFocus={onFocus}
          />
        ))}
      </FocusGroup>
      <View style={styles.said}>
        <Text style={[styles.label, { color: aimed ? skin.ink : skin.ink3 }]} numberOfLines={2}>
          {said.label}
          {said.detail ? <Text style={[styles.detail, { color: skin.ink3 }]}>{`   ${said.detail}`}</Text> : null}
        </Text>
      </View>
    </View>
  );
});

const SheetPicto = memo(function SheetPicto({ action, focusKey, onPress, onFocus }: {
  action: SheetActionModel;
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
      {(focused) => <Picto action={action} focused={focused} />}
    </FocusTarget>
  );
});

function Picto({ action, focused }: { action: SheetActionModel; focused: boolean }) {
  const skin = useSkin();
  const p = useFocusProgress(focused);
  const lift = useAnimatedStyle(() => ({ transform: [{ scale: 1 + LIFT * p.value }] }));
  if (action.kind === "play" || action.kind === "request") {
    return (
      <Animated.View style={lift}>
        <BrandPill progress={p} radius={SIZE / 2}>
          <View style={styles.face}><SheetGlyph kind={action.kind} color={colors.onPlay} size={GLYPH} /></View>
        </BrandPill>
      </Animated.View>
    );
  }
  const color = focused ? FOCUS_INK : action.active ? skin.key : skin.ink;
  return (
    <Animated.View style={[styles.face, styles.round, { backgroundColor: focused ? FOCUS_WHITE : skin.fill2 }, lift]}>
      <SheetGlyph kind={action.kind} active={action.active} color={color} size={GLYPH} />
    </Animated.View>
  );
}

const styles = StyleSheet.create({
  block: { gap: 22 },
  row: { flexDirection: "row", paddingHorizontal: PAD },
  face: { width: SIZE, height: SIZE, alignItems: "center", justifyContent: "center" },
  round: { borderRadius: SIZE / 2 },
  said: { paddingHorizontal: PAD, minHeight: 76 },
  label: { ...fonts.bold, fontSize: 28, lineHeight: 38 },
  detail: { ...fonts.medium, fontSize: 25, fontVariant: ["tabular-nums"] },
});
