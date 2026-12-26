import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { RapidRequest } from "@tentacle-tv/core/generated/RapidRequest";
import { Button, Icon, Title, Txt, useSkin, type IconName, type TextRole } from "@/kit";
import { kindIcon } from "./kinds";

interface AskedCardProps {
  request: RapidRequest;
  /** Notre code a été lu ailleurs (l'autre sens) : la question et la mise en garde ne sont pas les mêmes. */
  invited: boolean;
  /** Pourquoi la dernière réponse n'est pas partie. */
  said: string | null;
  answering: "approve" | "deny" | null;
  onDecide: (gesture: "approve" | "deny") => void;
}

/**
 * QUI demande : on reconnaît l'appareil avant de lui ouvrir son compte. Ce que le serveur a constaté — la sorte, le nom,
 * le réseau, ce qui sera remis —, jamais ce que l'appareil prétend.
 */
export const AskedCard = memo(function AskedCard({ request, invited, said, answering, onDecide }: AskedCardProps) {
  const { t, i18n } = useTranslation("quickConnect");
  const { styles } = useSkin();
  const known = i18n.exists(`quickConnect:kinds.${request.kind}`);
  const kind = known ? t(`kinds.${request.kind}`) : "";
  const name = request.deviceName || kind;
  return (
    <View style={st.card}>
      <View style={st.who}>
        <View style={st.sign}>
          <Animated.View style={[StyleSheet.absoluteFill, st.signFill, styles.fill.soft]} />
          <Icon name={kindIcon(request.kind)} size={30} tone="key" />
        </View>
        <View style={st.grow}>
          {invited ? null : <Txt kind="note" tone="ink2">{t("confirmTitle")}</Txt>}
          <Title size="card" lines={3}>{invited ? t("invite.asked", { name }) : name}</Title>
          {invited ? <Txt kind="note" tone="ink2">{t("invite.askedHint")}</Txt> : null}
          <Txt kind="note" tone="ink3">{[kind, t(`origin.${request.origin}`)].filter(Boolean).join(" · ")}</Txt>
        </View>
      </View>
      <View style={st.facts}>
        <Fact icon="key-regular">{t(`grants.${request.grants}`)}</Fact>
        {request.keyVerified ? <Fact icon="shield_check-regular" tone="ok">{t("keyVerified")}</Fact> : null}
        {request.administrator && request.grants === "account" ? <Fact icon="shield_warning-regular" tone="warn">{t("administratorNote")}</Fact> : null}
        {request.origin === "remote" ? <Fact icon="warning-regular" tone="warn">{t(invited ? "invite.remoteWarning" : "remoteWarning")}</Fact> : null}
      </View>
      {said ? (
        <View accessible accessibilityRole="alert" accessibilityLiveRegion="polite"><Txt kind="note" tone="bad">{said}</Txt></View>
      ) : null}
      <View style={st.gestures}>
        <Button kind="action" wide busy={answering === "approve"} disabled={answering === "deny"} onPress={() => onDecide("approve")}>{t("connect")}</Button>
        <Button wide busy={answering === "deny"} disabled={answering === "approve"} onPress={() => onDecide("deny")}>{t("deny")}</Button>
      </View>
    </View>
  );
});

function Fact({ icon, tone = "ink3", children }: { icon: IconName; tone?: TextRole; children: string }) {
  return (
    <View style={st.fact}>
      <Icon name={icon} size={18} tone={tone} />
      <Txt kind="note" tone={tone === "ink3" ? "ink2" : tone} style={st.grow}>{children}</Txt>
    </View>
  );
}

const st = StyleSheet.create({
  card: { gap: 18 },
  who: { flexDirection: "row", alignItems: "center", gap: 16 },
  sign: { width: 64, height: 64, alignItems: "center", justifyContent: "center" },
  signFill: { borderRadius: 20 },
  grow: { flex: 1, gap: 3 },
  facts: { gap: 10 },
  fact: { flexDirection: "row", alignItems: "flex-start", gap: 10 },
  gestures: { gap: 10 },
});
