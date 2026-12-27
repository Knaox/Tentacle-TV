import { useState } from "react";
import { Share, StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { AppearanceSkin } from "@tentacle-tv/core/generated/AppearanceSkin";
import { Button, Field, Tag, Title } from "@/kit";
import { Sheet, SheetBody, toast } from "@/kit/shell";

/** Le thème, en un code qu'on envoie à quelqu'un ou qu'on reçoit. Le même que celui du bureau. */
export function ThemeCode({ code, example, onUse }: { code: string; example: string; onUse: (skin: AppearanceSkin) => void }) {
  const { t } = useTranslation(["mueSettings", "settingsMobile", "common"]);
  const [open, setOpen] = useState(false);
  const [text, setText] = useState("");
  const [error, setError] = useState<string | null>(null);
  const use = async () => {
    const door = await whenCoreDoorSettled();
    const read = door ? await askCore(door, { domain: "appearance", type: "readCode", text }) : null;
    if (!read?.ok || !read.data) { setError(t("mueSettings:theme.refused", { example })); return; }
    onUse(read.data.skin);
    setOpen(false);
    setText("");
    toast({ text: t("mueSettings:theme.applied") });
  };
  return (
    <>
      <View style={st.code}><Tag>{code}</Tag></View>
      <View style={st.row}>
        <Button size="small" icon="share_network-regular" onPress={() => void Share.share({ message: code })}>{t("settingsMobile:me.share")}</Button>
        <Button size="small" icon="copy-regular" onPress={() => { setError(null); setOpen(true); }}>{t("mueSettings:theme.paste")}</Button>
      </View>
      <Sheet visible={open} onClose={() => setOpen(false)} label={t("mueSettings:theme.paste")}>
        <SheetBody>
          <Title size="card">{t("mueSettings:theme.paste")}</Title>
          <View style={st.field}>
            <Field
              label={t("settingsMobile:me.themeCode")} value={text} onChange={(next) => { setText(next); setError(null); }} placeholder={example} error={error}
              autoCapitalize="none" autoCorrect={false} autoFocus returnKeyType="done" onSubmitEditing={() => void use()}
            />
          </View>
          <Button kind="action" wide disabled={text.trim() === ""} onPress={() => void use()}>{t("settingsMobile:me.useTheme")}</Button>
        </SheetBody>
      </Sheet>
    </>
  );
}

const st = StyleSheet.create({ code: { marginTop: 14 }, row: { flexDirection: "row", flexWrap: "wrap", gap: 8, marginTop: 12 }, field: { marginTop: 14, marginBottom: 16 } });
