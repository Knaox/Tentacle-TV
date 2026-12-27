/** Les réglages d'une ligne ou d'une cellule : montrés tout de suite, enregistrés aussitôt, rendus si l'extension refuse. */
import { memo, useEffect, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useRunning, useViewScope } from "../act/ViewScope";
import { FieldView } from "../fields/FieldView";
import type { ViewField, ViewValue } from "../types";

export const LineControls = memo(function LineControls({ controls, at }: { controls: readonly ViewField[]; at: string }) {
  return <View style={st.controls}>{controls.map((field) => <Control key={field.key} field={field} at={at} />)}</View>;
});

export function Control({ field, at, bare }: { field: ViewField; at: string; bare?: boolean }) {
  const { act } = useViewScope();
  const [held, setHeld] = useState<{ value: ViewValue } | null>(null);
  const busy = useRunning(at, field.change?.id ?? "");
  // L'enregistrement est fini, ou la vue a changé : c'est elle qui dit la valeur.
  useEffect(() => { if (!busy) setHeld(null); }, [busy, field.value]);
  const save = (value: ViewValue) => {
    setHeld({ value });
    if (field.change) act(field.change, { at, values: { [field.key]: value } });
  };
  return <FieldView field={field} value={held ? held.value : field.value} onChange={(value) => setHeld({ value })} onDone={save} bare={bare} inline />;
}

const st = StyleSheet.create({ controls: { gap: 12, paddingBottom: 12 } });
