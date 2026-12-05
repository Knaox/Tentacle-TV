/**
 * Connexion rapide (mobile, S1205) — « Connecter un appareil » : viser le QR code qu'affiche l'appareil à connecter
 * (le bureau, une TV, un autre téléphone) ou saisir son code, voir CE QUE le serveur sait de la demande, puis
 * « Connecter » ou « Ce n'est pas moi ». Le viseur et la saisie sont sur le même écran : un appareil photo refusé
 * ou absent (simulateur) ne bloque rien. Ouvert aussi par un lien `tentacle://quick-connect#…` (`initialLink`).
 */

import { useEffect, useState } from "react";
import { StyleSheet, Text, View } from "react-native";
import { useRouter } from "expo-router";
import { Feather } from "@expo/vector-icons";
import { useTranslation } from "react-i18next";
import { quickConnectTargetOfScan, quickConnectTargetOfTyped } from "@tentacle-tv/shared";
import { spacing, typography, useTheme, useThemedStyles, type AppTheme } from "@/theme";
import { AuthNotice, AuthPrimaryButton } from "@/components/auth/AuthControls";
import { AuthTextField } from "@/components/auth/AuthTextField";
import { backOrHome } from "@/utils/backOrHome";
import { SettingsScaffold } from "@/screens/settings/SettingsScaffold";
import { QuickConnectConfirmCard } from "./QuickConnectConfirmCard";
import { QuickConnectScanner } from "./QuickConnectScanner";
import { useQuickConnectApproval } from "./useQuickConnectApproval";

export function QuickConnectScreen({ initialLink }: { initialLink?: string }) {
  const { t } = useTranslation("quickConnect");
  const theme = useTheme();
  const st = useThemedStyles(makeStyles);
  const router = useRouter();
  const { step, submit, decide, reset } = useQuickConnectApproval();
  const [typed, setTyped] = useState("");
  const [badCode, setBadCode] = useState(false);

  // Arrivé par un lien de QR (l'appareil photo d'iOS l'a ouvert) : on le vérifie tout de suite.
  useEffect(() => {
    const target = initialLink ? quickConnectTargetOfScan(initialLink) : null;
    if (target) submit(target);
    // eslint-disable-next-line react-hooks/exhaustive-deps -- une fois, à l'arrivée
  }, [initialLink]);

  const checkTyped = () => {
    const target = quickConnectTargetOfTyped(typed);
    setBadCode(target === null);
    if (target) submit(target);
  };

  const looking = step.kind === "looking";
  const choosing = step.kind === "idle" || step.kind === "looking" || step.kind === "refused";

  return (
    <SettingsScaffold title={t("connectDevice")}>
      {choosing ? (
        <View style={st.body}>
          <Text style={st.intro}>{t("connectDeviceHint")}</Text>
          <QuickConnectScanner active={step.kind === "idle" || step.kind === "refused"} onTarget={submit} />
          {step.kind === "refused" ? (
            <AuthNotice tone="error" style={st.notice}>
              {step.refusal === "other_server" ? t("otherServer") : t(`refusals.${step.refusal}`)}
            </AuthNotice>
          ) : null}
          <Text style={st.or} accessibilityRole="header">{t("typeCodeInstead")}</Text>
          <AuthTextField
            label={t("codeLabel")}
            icon="hash"
            value={typed}
            onChangeText={(text) => {
              setTyped(text);
              setBadCode(false);
            }}
            placeholder="123456"
            hint={badCode ? t("badCode") : t("approveExpireNote")}
            autoCapitalize="characters"
            autoCorrect={false}
            returnKeyType="go"
            onSubmitEditing={checkTyped}
            editable={!looking}
          />
          <AuthPrimaryButton label={t("checkCode")} loadingLabel={t("checking")} loading={looking} disabled={typed.trim() === ""} onPress={checkTyped} style={st.check} />
        </View>
      ) : null}

      {step.kind === "confirm" || step.kind === "deciding" ? (
        <QuickConnectConfirmCard lookup={step.lookup} deciding={step.kind === "deciding" ? step.approving : null} onDecide={decide} />
      ) : null}

      {step.kind === "approved" || step.kind === "denied" ? (
        <View style={st.done} accessibilityLiveRegion="polite">
          <Feather name={step.kind === "approved" ? "check-circle" : "x-circle"} size={44} color={step.kind === "approved" ? theme.colors.brand.light : theme.colors.text.tertiary} />
          <Text style={st.doneText}>
            {step.kind === "approved" ? (step.deviceName ? t("approved", { name: step.deviceName }) : t("approvedUnnamed")) : t("denied")}
          </Text>
          <AuthPrimaryButton label={t("done")} onPress={() => backOrHome(router)} style={st.check} />
          <Text
            style={st.again}
            accessibilityRole="button"
            onPress={() => {
              setTyped("");
              reset();
            }}
          >
            {t("connectDevice")}
          </Text>
        </View>
      ) : null}
    </SettingsScaffold>
  );
}

const makeStyles = (t: AppTheme) =>
  StyleSheet.create({
    body: { gap: spacing.md },
    intro: { ...typography.body, color: t.colors.text.secondary },
    notice: { marginTop: 0 },
    or: { ...typography.caption, color: t.colors.text.tertiary, marginTop: spacing.md },
    check: { marginTop: spacing.sm },
    done: { alignItems: "center", gap: spacing.md, paddingVertical: spacing.xl },
    doneText: { ...typography.subtitle, color: t.colors.text.primary, textAlign: "center" },
    again: { ...typography.body, color: t.colors.brand.light, paddingVertical: spacing.sm, minHeight: 44 },
  });
