/** Un formulaire : ses champs, son envoi. Une relecture de la vue ne défait jamais une saisie en cours. */
import { memo, useCallback, useState } from "react";
import { StyleSheet, View } from "react-native";
import { ActionButton } from "../nodes/ActionButton";
import type { NodeOf, ViewValue } from "../types";
import { FieldView } from "./FieldView";
import { missesOne, sentValues } from "./values";

export const FormNode = memo(function FormNode({ node, at }: { node: NodeOf<"form">; at: string }) {
  const { fields, submit, secondary } = node;
  const [edited, setEdited] = useState<Record<string, ViewValue>>({});
  const change = useCallback((key: string, value: ViewValue) => setEdited((was) => ({ ...was, [key]: value })), []);
  const lacking = missesOne(fields, edited);
  const values = () => sentValues(fields, edited);
  return (
    <View style={st.form}>
      {fields.map((field) => (
        <FieldView key={field.key} field={field} value={field.key in edited ? edited[field.key] : field.value} onChange={(value) => change(field.key, value)} bare={fields.length === 1 && field.kind === "multiselect"} />
      ))}
      <View style={st.actions}>
        <ActionButton action={lacking ? { ...submit, disabled: true } : submit} at={at} values={values} lead wide />
        {secondary.map((action) => <ActionButton key={action.id} action={action} at={at} values={values} wide />)}
      </View>
    </View>
  );
});

const st = StyleSheet.create({ form: { gap: 20 }, actions: { gap: 10 } });
