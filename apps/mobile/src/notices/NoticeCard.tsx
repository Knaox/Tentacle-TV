import { memo } from "react";
import { StyleSheet, View } from "react-native";
import Animated from "react-native-reanimated";
import { useTranslation } from "react-i18next";
import type { NoticeSeverity } from "@tentacle-tv/shared";
import { Button, Icon, RoundButton, Txt, useSkin, type IconName, type TextRole } from "@/kit";
import { FLOAT_SHADOW } from "@/kit/theme/shadows";

export interface NoticeCardAction {
  label: string;
  onPress: () => void;
}

/** Les noms de la politique partagée (web, bureau, mobile) ; ici, l'icône du kit qui les dit. */
export type NoticeIcon = "server" | "key" | "check" | "alert-triangle" | "activity" | "info" | "wifi-off";
const ICONS: Record<NoticeIcon, IconName> = {
  server: "hard_drives-regular", key: "key-regular", check: "check-bold", "alert-triangle": "warning-regular", activity: "pulse-regular", info: "info-regular",
  "wifi-off": "wifi_slash-regular",
};

/** Les sévérités de la politique partagée, plus la réussite d'un message bref (`toastStore`). */
export type NoticeCardSeverity = NoticeSeverity | "success";
const TONES: Record<NoticeCardSeverity, TextRole> = { blocking: "bad", recommendation: "key", info: "key", success: "key" };

interface Props {
  severity: NoticeCardSeverity;
  icon: NoticeIcon;
  title?: string;
  lines: string[];
  primary?: NoticeCardAction;
  secondary?: NoticeCardAction;
  onClose: () => void;
}

/**
 * Un avertissement : une carte pleine sous l'en-tête, son icône, ce qu'il dit, ce qu'on peut y faire. La croix reste toujours là ;
 * glisser vers le haut ou sur le côté ferme aussi. Pleine, pas en verre : elle se lit sur n'importe quelle image.
 */
export const NoticeCard = memo(function NoticeCard({ severity, icon, title, lines, primary, secondary, onClose }: Props) {
  const { t } = useTranslation("notices");
  const { styles, mode } = useSkin();
  return (
    <Animated.View style={[st.card, { boxShadow: FLOAT_SHADOW[mode] }, styles.fill.glassSolid]}>
      <Animated.View pointerEvents="none" style={[st.edge, styles.edge.rim2]} />
      <View style={st.head}>
        <View style={st.icon}><Icon name={ICONS[icon]} size={20} tone={TONES[severity]} /></View>
        <View accessible accessibilityRole={severity === "blocking" ? "alert" : "summary"} accessibilityLabel={[title, ...lines].filter(Boolean).join(". ")} style={st.words}>
          {title ? <Txt kind="strong">{title}</Txt> : null}
          {lines.map((line, index) => <Txt key={index} kind="note" tone={title ? "ink2" : "ink"}>{line}</Txt>)}
        </View>
        <RoundButton icon="x-bold" kind="quiet" size={36} label={t("close")} onPress={onClose} style={st.close} />
      </View>
      {primary || secondary ? (
        <View style={st.actions}>
          {primary ? <Button size="small" onPress={primary.onPress}>{primary.label}</Button> : null}
          {secondary ? <Button size="small" kind="quiet" onPress={secondary.onPress}>{secondary.label}</Button> : null}
        </View>
      ) : null}
    </Animated.View>
  );
});

const st = StyleSheet.create({
  card: { width: "100%", borderRadius: 24, paddingVertical: 14, paddingLeft: 18, paddingRight: 10, gap: 12 },
  edge: { ...StyleSheet.absoluteFillObject, borderRadius: 24, borderWidth: StyleSheet.hairlineWidth },
  head: { flexDirection: "row", gap: 12, alignItems: "flex-start" },
  icon: { paddingTop: 1 },
  words: { flex: 1, gap: 3 },
  close: { marginTop: -8 },
  actions: { flexDirection: "row", flexWrap: "wrap", gap: 8, paddingLeft: 32 },
});
