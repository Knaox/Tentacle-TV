import { useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { Bone, Button, Icon, Title } from "@/kit";
import { useScreenBack } from "@/kit/navigation";
import { askSession } from "@/session/engineSession";
import { CodeField } from "./CodeField";
import { RapidPage } from "./RapidPage";

const ENTRY = { domain: "accounts", type: "pairEntry", pairTv: "jellyfin", quickConnect: "jellyfin" } as const;

/**
 * En connexion directe : le Quick Connect de JELLYFIN. L'appareil neuf affiche six chiffres, on les tape ici, et Jellyfin
 * lui ouvre ce compte. Le nom, les phrases et la longueur du code viennent du moteur. Pas de viseur : ce code n'a pas de
 * QR code.
 */
export function JellyfinApprove() {
  const { t } = useTranslation(["pairing", "settingsMobile", "quickConnect", "common"]);
  const { back } = useScreenBack();
  const words = useCoreQuery(ENTRY).data;
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [done, setDone] = useState<string | null>(null);

  const approve = async (code: string) => {
    setBusy(true);
    setError(null);
    const answer = await askSession({ domain: "accounts", type: "approveCode", code });
    const said = answer.ok ? await askSession({ domain: "accounts", type: "quickConnectOutcome", outcome: answer.data }) : null;
    setBusy(false);
    const text = said?.ok ? t(said.data) : t("pairing:quick.failed");
    if (answer.ok && (answer.data === "approved" || answer.data === "alreadyApproved")) setDone(text);
    else setError(text);
  };

  return (
    <RapidPage
      title={t(words?.titleKey ?? "pairing:quick.nameJellyfin")} lead={words?.leadKey ? t(words.leadKey) : ""}
      back={{ label: t("settingsMobile:sections.tv"), onPress: back }}
    >
      {!words ? <Bone height={54} radius={16} style={st.form} /> : done ? (
        <View style={st.done} accessibilityLiveRegion="polite">
          <Icon name="check_circle-fill" size={44} tone="ok" />
          <Title size="card">{done}</Title>
          <Button wide onPress={() => setDone(null)} style={st.again}>{t("quickConnect:connectDevice")}</Button>
        </View>
      ) : (
        <CodeField
          busy={busy} error={error} keyboard="number-pad" label={t("pairing:quick.codeLabel")} submit={t(words.submitKey)}
          help={`${t(words.hintKey)} ${t(words.expireKey)}`} onCode={(code) => void approve(code)} onChange={() => setError(null)}
        />
      )}
    </RapidPage>
  );
}

const st = StyleSheet.create({ form: { maxWidth: 460 }, done: { gap: 10, maxWidth: 460 }, again: { marginTop: 10 } });
