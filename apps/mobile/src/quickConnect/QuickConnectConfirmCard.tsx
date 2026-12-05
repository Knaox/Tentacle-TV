/**
 * Connexion rapide (mobile, S1205) — « Connecter cet appareil ? » : ce que le serveur a CONSTATÉ de la demande
 * (`lookup` : sorte, nom, réseau, ce qui sera remis, clé vérifiée par le QR), puis un seul appel principal,
 * « Connecter », et « Ce n'est pas moi » à côté. À distance, l'avertissement de ne valider qu'un code qu'on a sous
 * les yeux ; un compte administrateur sait que l'appareil le sera aussi.
 */

import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { Feather } from "@expo/vector-icons";
import { useTranslation } from "react-i18next";
import type { QuickConnectKind, QuickConnectLookupReply } from "@tentacle-tv/shared";
import { RADIUS, spacing, typography, useTheme, useThemedStyles, type AppTheme } from "@/theme";
import { AuthLink, AuthNotice, AuthPrimaryButton } from "@/components/auth/AuthControls";

interface Props {
  lookup: QuickConnectLookupReply;
  /** `true` : « Connecter » en cours ; `false` : « Ce n'est pas moi » en cours ; `null` : rien. */
  deciding: boolean | null;
  onDecide: (approving: boolean) => void;
}

const KIND_ICON: Record<QuickConnectKind, keyof typeof Feather.glyphMap> = {
  tv: "tv",
  mobile: "smartphone",
  desktop: "monitor",
  web: "globe",
};

export const QuickConnectConfirmCard = memo(function QuickConnectConfirmCard({ lookup, deciding, onDecide }: Props) {
  const { t } = useTranslation("quickConnect");
  const theme = useTheme();
  const st = useThemedStyles(makeStyles);
  const busy = deciding !== null;
  return (
    <View style={st.card}>
      <Text style={st.title} accessibilityRole="header">{t("confirmTitle")}</Text>
      <View style={st.device}>
        <View style={st.icon}>
          <Feather name={KIND_ICON[lookup.kind]} size={24} color={theme.colors.brand.light} />
        </View>
        <View style={st.deviceText}>
          <Text style={st.name} numberOfLines={2}>{lookup.deviceName || t(`kinds.${lookup.kind}`)}</Text>
          <Text style={st.meta}>{`${t(`kinds.${lookup.kind}`)} · ${t(`origin.${lookup.origin}`)}`}</Text>
        </View>
      </View>
      <View style={st.facts}>
        <Fact icon="key" text={t(`grants.${lookup.grants}`)} />
        {lookup.keyVerified ? <Fact icon="check-circle" text={t("keyVerified")} accent /> : null}
        {lookup.administrator && lookup.grants === "account" ? <Fact icon="shield" text={t("administratorNote")} /> : null}
      </View>
      {lookup.origin === "remote" ? (
        <AuthNotice tone="info" style={st.warning}>
          {t("remoteWarning")}
        </AuthNotice>
      ) : null}
      <AuthPrimaryButton
        label={t("connect")}
        loadingLabel={t("approving")}
        loading={deciding === true}
        disabled={busy}
        onPress={() => onDecide(true)}
        style={st.connect}
      />
      <AuthLink label={t("deny")} accessibilityRole="button" onPress={() => (busy ? undefined : onDecide(false))} style={st.deny} />
    </View>
  );
});

function Fact({ icon, text, accent = false }: { icon: keyof typeof Feather.glyphMap; text: string; accent?: boolean }) {
  const theme = useTheme();
  const st = useThemedStyles(makeStyles);
  return (
    <View style={st.fact}>
      <Feather name={icon} size={14} color={accent ? theme.colors.brand.light : theme.colors.text.tertiary} />
      <Text style={st.factText}>{text}</Text>
    </View>
  );
}

const makeStyles = (t: AppTheme) =>
  StyleSheet.create({
    card: { borderRadius: RADIUS.xl, padding: spacing.lg, backgroundColor: t.colors.surface.s1, gap: spacing.md },
    title: { ...typography.subtitle, color: t.colors.text.primary },
    device: { flexDirection: "row", alignItems: "center", gap: spacing.md },
    icon: { width: 48, height: 48, borderRadius: RADIUS.lg, alignItems: "center", justifyContent: "center", backgroundColor: t.colors.surface.s2 },
    deviceText: { flex: 1, minWidth: 0 },
    name: { ...typography.bodyBold, color: t.colors.text.primary },
    meta: { ...typography.small, color: t.colors.text.secondary, marginTop: 2 },
    facts: { gap: spacing.sm },
    fact: { flexDirection: "row", alignItems: "center", gap: spacing.sm },
    factText: { ...typography.small, color: t.colors.text.secondary, flexShrink: 1 },
    warning: { marginTop: 0 },
    connect: { marginTop: spacing.sm },
    deny: { alignSelf: "center" },
  });
