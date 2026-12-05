/**
 * Connexion rapide (mobile, S1205) — l'entrée, en tête de « TV et appareils » : « Connexion rapide », la consigne, et
 * « Connecter un appareil » qui ouvre le viseur. Le bureau dit justement « sur un appareil déjà connecté, ouvrez
 * Réglages › Connexion rapide ». Seulement si le serveur déclare `account.quickConnect`, que l'administration ne
 * l'a pas coupée, et pour une session PERSONNELLE (jamais un profil de la Famille) : `useQuickConnectEntry`.
 */

import { StyleSheet, Text, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useQuickConnectEntry } from "@tentacle-tv/api-client";
import { FONT_FAMILY, LETTER_SPACING, spacing, typography, useThemedStyles, type AppTheme } from "@/theme";
import { AuthPrimaryButton } from "@/components/auth/AuthControls";
import { useIsProfileSession } from "@/accountAccess/profileSessionAdapter";

export const QUICK_CONNECT_ROUTE = "/quick-connect";

export function QuickConnectEntry() {
  const { t } = useTranslation("quickConnect");
  const st = useThemedStyles(makeStyles);
  const router = useRouter();
  const shown = useQuickConnectEntry(useIsProfileSession());
  if (!shown) return null;
  return (
    <View style={st.wrap}>
      <Text style={st.title} accessibilityRole="header">{t("title")}</Text>
      <Text style={st.hint}>{t("connectDeviceHint")}</Text>
      <AuthPrimaryButton label={t("connectDevice")} onPress={() => router.push(QUICK_CONNECT_ROUTE)} />
    </View>
  );
}

const makeStyles = (t: AppTheme) =>
  StyleSheet.create({
    wrap: { marginBottom: spacing.xl },
    title: {
      ...typography.caption,
      fontFamily: FONT_FAMILY.semibold,
      letterSpacing: LETTER_SPACING.wide,
      color: t.colors.text.tertiary,
      textTransform: "uppercase",
      marginBottom: spacing.sm,
      marginLeft: spacing.xs,
    },
    hint: { ...typography.body, color: t.colors.text.secondary, marginBottom: spacing.md, marginLeft: spacing.xs },
  });
