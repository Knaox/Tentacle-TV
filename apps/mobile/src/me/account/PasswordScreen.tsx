/** MOT DE PASSE : l'ancien, le nouveau, le même encore. Il change chez Jellyfin, avec un serveur Tentacle comme en direct. */
import { useRef, useState } from "react";
import { StyleSheet, View, type TextInput } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreGesture } from "@tentacle-tv/api-client";
import { KeyboardAvoidingArea } from "@/components/ui/KeyboardAvoidingArea";
import { Button, Field } from "@/kit";
import { useScreenBack } from "@/kit/navigation";
import { toast } from "@/kit/shell";
import { haptic } from "@/utils/haptics";
import { MePage } from "../parts/Page";
import { passwordProblem } from "./passwordRule";
import { usePasswordMin } from "./usePasswordMin";

export function PasswordScreen() {
  const { t } = useTranslation(["preferences", "settingsMobile", "mue"]);
  const { back } = useScreenBack();
  const [current, setCurrent] = useState("");
  const [next, setNext] = useState("");
  const [again, setAgain] = useState("");
  const [error, setError] = useState<{ field: "current" | "next" | "again"; text: string } | null>(null);
  const shortest = usePasswordMin() ?? 1;
  const second = useRef<TextInput>(null);
  const third = useRef<TextInput>(null);
  const { run, pending } = useCoreGesture({
    ask: () => ({ domain: "accounts", type: "changePassword", current, next }),
    done: () => { haptic("success"); toast({ text: t("settingsMobile:me.passwordDone") }); back(); },
    refused: (code) => {
      haptic("notice");
      setError(code === "accounts_password_wrong" ? { field: "current", text: t("settingsMobile:me.passwordWrong") } : { field: "again", text: t("passwordChangeError") });
    },
  });
  const submit = () => {
    const problem = passwordProblem(next, again, shortest);
    if (problem === "short") setError({ field: "next", text: t("passwordTooShort") });
    else if (problem === "different") setError({ field: "again", text: t("passwordMismatch") });
    else { setError(null); void run(undefined); }
  };
  const edit = (set: (text: string) => void) => (text: string) => { set(text); setError(null); };
  const secret = { show: t("showPassword"), hide: t("hidePassword") };
  const errorOf = (field: "current" | "next" | "again") => (error?.field === field ? error.text : null);
  return (
    <KeyboardAvoidingArea>
      <MePage title={t("changePasswordTitle")} lead={t("settingsMobile:me.passwordLead")} from={t("settingsMobile:sections.account")}>
        <View style={st.form}>
          <Field label={t("currentPassword")} value={current} onChange={edit(setCurrent)} secret={secret} error={errorOf("current")} autoComplete="current-password" textContentType="password" returnKeyType="next" onSubmitEditing={() => second.current?.focus()} />
          <Field ref={second} label={t("newPassword")} value={next} onChange={edit(setNext)} secret={secret} error={errorOf("next")} autoComplete="new-password" textContentType="newPassword" returnKeyType="next" onSubmitEditing={() => third.current?.focus()} />
          <Field ref={third} label={t("mue:enter.again")} value={again} onChange={edit(setAgain)} secret={secret} error={errorOf("again")} autoComplete="new-password" textContentType="newPassword" returnKeyType="done" onSubmitEditing={submit} />
          <Button kind="action" size="big" wide busy={pending} disabled={!current || !next || !again} onPress={submit}>{t("settingsMobile:me.save")}</Button>
        </View>
      </MePage>
    </KeyboardAvoidingArea>
  );
}

const st = StyleSheet.create({ form: { gap: 16, maxWidth: 460 } });
