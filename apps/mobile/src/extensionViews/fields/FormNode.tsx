/** Un formulaire : ses champs, son envoi. Une relecture de la vue ne défait jamais une saisie en cours. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { ActionButton } from "../nodes/ActionButton";
import type { NodeOf } from "../types";
import { FieldView } from "./FieldView";
import { useForm } from "./useForm";

export const FormNode = memo(function FormNode({ node, at }: { node: NodeOf<"form">; at: string }) {
  const { fields, submit, secondary } = node;
  const { edited, change, ready, values } = useForm(fields);
  return (
    <View style={st.form}>
      {fields.map((field) => (
        <FieldView key={field.key} field={field} value={field.key in edited ? edited[field.key] : field.value} onChange={(value) => change(field.key, value)} bare={fields.length === 1 && field.kind === "multiselect"} />
      ))}
      <View style={st.actions}>
        <ActionButton action={ready ? submit : { ...submit, disabled: true }} at={at} values={values} lead wide />
        {secondary.map((action) => <ActionButton key={action.id} action={action} at={at} values={values} wide />)}
      </View>
    </View>
  );
});

const st = StyleSheet.create({ form: { gap: 20 }, actions: { gap: 10 } });
