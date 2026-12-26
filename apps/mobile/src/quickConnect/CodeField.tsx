import { memo, useCallback, useContext, useState } from "react";
import { StyleSheet, View, type KeyboardTypeOptions } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { GateButtonPlace } from "@/auth/gate/useFormInReach";
import { Button, Field, Txt } from "@/kit";
import { lastDigitTyped } from "./codeShape";

interface CodeFieldProps {
  /** L'app attend une réponse : le champ se tait. */
  busy: boolean;
  /** Pourquoi le dernier code n'a pas abouti. */
  error: string | null;
  keyboard: KeyboardTypeOptions;
  onCode: (code: string) => void;
  onChange?: () => void;
  /** Le nom du champ et du bouton, quand ce ne sont pas ceux de la page. */
  label?: string;
  submit?: string;
  help?: string;
}

/** « Ou le code » : un champ et son bouton. Au dernier chiffre, la demande part toute seule. */
export const CodeField = memo(function CodeField({ busy, error, keyboard, onCode, onChange, label, submit, help }: CodeFieldProps) {
  const { t } = useTranslation(["quickConnect", "common"]);
  const [code, setCode] = useState("");
  // La longueur d'un code est au moteur ; sans sa réponse, le bouton suffit.
  const length = useCoreQuery({ domain: "accounts", type: "pairEntry", pairTv: null, quickConnect: "tentacle" }).data?.codeLength;
  const send = (text: string) => { if (!busy && text.trim()) onCode(text); };
  const change = useCallback((text: string) => {
    onChange?.();
    setCode(text);
    if (length && lastDigitTyped(code, text, length)) onCode(text);
  }, [code, length, onChange, onCode]);
  return (
    <View style={st.form}>
      <Field
        label={label ?? t("quickConnect:phone.orCode")} value={code} onChange={change} placeholder="482 913" error={error}
        keyboardType={keyboard} autoCapitalize="characters" autoCorrect={false} autoComplete="off" textContentType="none" spellCheck={false}
        returnKeyType="go" editable={!busy} onSubmitEditing={() => send(code)}
      />
      <View ref={useContext(GateButtonPlace)} collapsable={false}>
        <Button kind="action" wide busy={busy} disabled={!code.trim()} onPress={() => send(code)}>{submit ?? t("common:continueLabel")}</Button>
      </View>
      {help ? <Txt kind="note" tone="ink3">{help}</Txt> : null}
    </View>
  );
});

const st = StyleSheet.create({ form: { gap: 16, width: "100%", maxWidth: 460 } });
