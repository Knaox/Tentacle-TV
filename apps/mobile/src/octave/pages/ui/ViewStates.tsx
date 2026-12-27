/** Octave mobile — ce que dit une page qui n'a rien à montrer : vide, en panne, ou en attente (des lignes à leur place). */
import { memo, type ReactNode } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Bone, Button, Message, type IconName } from "@/kit";
import { TRACK_ROW_HEIGHT } from "./rowSize";

/** Une page vide : une phrase, une explication, une sortie. */
export function EmptyState({ icon, title, hint, action }: { icon: IconName; title: string; hint?: string; action?: ReactNode }) {
  return <Message art={{ icon }} title={title} text={hint} style={st.empty}>{action}</Message>;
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
  empty: { paddingVertical: 32 },
  row: { height: TRACK_ROW_HEIGHT, flexDirection: "row", alignItems: "center", gap: 13 },
  words: { flex: 1, gap: 8 },
});
