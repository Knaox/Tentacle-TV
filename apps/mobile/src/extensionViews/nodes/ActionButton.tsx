/** Un geste d'une vue, en bouton : il dit « en cours » dès qu'on le touche. `lead` : LE geste de l'écran, en dégradé. */
import { memo } from "react";
import { StyleSheet, View, type StyleProp, type ViewStyle } from "react-native";
import { Bone, Button, RoundButton, ToggleButton, type ButtonKind, type ButtonSize } from "@/kit";
import { actionIcon, markOf } from "../act/looks";
import { useRunning, useUnsure, useViewScope, type ActOptions } from "../act/ViewScope";
import type { ViewAction, ViewValue } from "../types";

interface ActionButtonProps {
  action: ViewAction;
  at: string;
  /** Demandées au moment du geste. */
  values?: () => Promise<Record<string, ViewValue>>;
  from?: ActOptions["from"];
  lead?: boolean;
  /** Sur une image. */
  glass?: boolean;
  size?: ButtonSize;
  wide?: boolean;
  /** Dans la tête d'une fiche : une offre montrée de mémoire garde sa place sans rien dire. Ailleurs, elle attend au toucher. */
  hushed?: boolean;
}

/** À peu près la largeur d'un bouton et de son libellé. */
const HUSHED = 190;

export const ActionButton = memo(function ActionButton({ action, at, values, from, lead, glass, size, wide, hushed }: ActionButtonProps) {
  const { act } = useViewScope();
  const busy = useRunning(at, action.id);
  const kind: ButtonKind = lead && action.tone === "primary" ? "action" : glass ? "glass" : action.tone === "quiet" && !wide ? "quiet" : "plain";
  const unsure = useUnsure(action);
  const go = () => { if (values) void values().then((filled) => act(action, { at, values: filled, from }), () => undefined); else act(action, { at, from }); };
  if (hushed && unsure) return <Bone width={wide ? "100%" : HUSHED} height={size === "big" ? 56 : 50} radius={28} />;
  return (
    <Button kind={kind} size={size} wide={wide} icon={actionIcon(action)} busy={busy} disabled={action.disabled} onPress={go}>
      {action.label}
    </Button>
  );
});

/** Une bascule du compte (Ma liste, j'aime) : ronde, pleine quand elle est posée. Les autres gestes discrets, ronds aussi. */
export const ActionRound = memo(function ActionRound({ action, at, glass, size = 50 }: { action: ViewAction; at: string; glass?: boolean; size?: number }) {
  const { act } = useViewScope();
  const busy = useRunning(at, action.id);
  const mark = markOf(action);
  const kind = glass ? "glass" : "plain";
  const go = () => act(action, { at });
  // L'extension ne dit pas l'état : le rond ne le montre pas non plus, et le moteur le lira au moment du geste.
  if (mark && !busy && action.pressed !== null) return <ToggleButton kind={kind} size={size} icon={mark} label={action.label} on={action.pressed} disabled={action.disabled} onChange={go} />;
  return <RoundButton kind={kind} size={size} icon={actionIcon(action) ?? "dots_three-bold"} label={action.label} busy={busy} disabled={action.disabled} onPress={go} />;
});

/** Des boutons côte à côte, qui passent à la ligne entiers. Un seul en dégradé : le premier que la vue met en avant. */
export function ActionButtons({ actions, at, lead, glass, style }: { actions: readonly ViewAction[]; at: string; lead?: boolean; glass?: boolean; style?: StyleProp<ViewStyle> }) {
  if (actions.length === 0) return null;
  const first = lead ? actions.find(({ tone }) => tone === "primary") : undefined;
  return (
    <View style={[st.row, style]}>
      {actions.map((action) => (markOf(action) ? <ActionRound key={action.id} action={action} at={at} glass={glass} /> : <ActionButton key={action.id} action={action} at={at} lead={action === first} glass={glass} />))}
    </View>
  );
}

const st = StyleSheet.create({ row: { flexDirection: "row", flexWrap: "wrap", alignItems: "center", gap: 10 } });
