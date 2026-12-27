/** Octave mobile — ce que dit une page qui n'a rien à montrer : vide, en panne, ou en attente (des lignes à leur place). */
import { memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Bone, Button, Icon, Title, Txt, type IconName } from "@/kit";
import { TRACK_ROW_HEIGHT } from "./rowSize";

/** Rien à montrer SOUS la tête d'une page : une phrase, une explication, une sortie. Le titre géant est déjà celui de la page. */
export function EmptyState({ icon, title, hint, action }: { icon: IconName; title: string; hint?: string; action?: ReactNode }) {
  return (
    <View style={st.empty}>
      <Icon name={icon} size={36} tone="ink3" />
      <Title size="section">{title}</Title>
      {hint ? <Txt tone="ink2">{hint}</Txt> : null}
      {action ? <View style={st.action}>{action}</View> : null}
    </View>
  );
}

export function ErrorState({ onRetry, message }: { onRetry: () => void; message?: string }) {
  const { t } = useTranslation("music");
  return (
    <EmptyState
      icon="warning_circle-regular" title={message ?? t("common.error")}
      action={<Button kind="action" icon="arrow_clockwise-bold" onPress={onRetry}>{t("common.retry")}</Button>}
    />
  );
}

export const TrackRowsSkeleton = memo(function TrackRowsSkeleton({ count = 8 }: { count?: number }) {
  return (
    <View accessibilityElementsHidden importantForAccessibility="no-hide-descendants">
      {Array.from({ length: count }, (_, i) => (
        <View key={i} style={st.row}>
          <Bone width={46} height={46} radius={9} rank={i} />
          <View style={st.words}>
            <Bone width="58%" height={13} radius={6} rank={i} />
            <Bone width="36%" height={11} radius={6} rank={i} />
          </View>
        </View>
      ))}
    </View>
  );
});

const st = StyleSheet.create({
  empty: { paddingVertical: 36, gap: 10, maxWidth: 460 },
  action: { marginTop: 12, gap: 10 },
  row: { height: TRACK_ROW_HEIGHT, flexDirection: "row", alignItems: "center", gap: 13 },
  words: { flex: 1, gap: 8 },
});
