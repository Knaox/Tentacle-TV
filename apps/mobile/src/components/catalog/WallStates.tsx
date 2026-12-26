/** Ce qui tient la place d'un mur : l'attente à sa forme, un mur vide, une panne. */
import { memo } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCoreFeature } from "@tentacle-tv/api-client";
import { useRouter } from "expo-router";
import { Bone, Button, Message, useKitSize, type GridLayout } from "@/kit";
import { rowHeight } from "./PosterWall";

export const WallWaiting = memo(function WallWaiting({ grid }: { grid: GridLayout }) {
  const { height } = useKitSize();
  const count = grid.columns * Math.max(2, Math.ceil((height * 0.6) / rowHeight(grid)));
  return (
    <View style={[st.waiting, { columnGap: grid.gap, rowGap: grid.rowGap }]} accessible={false} importantForAccessibility="no-hide-descendants" accessibilityElementsHidden>
      {Array.from({ length: count }, (_, i) => <Bone key={i} width={grid.cell} height={grid.cell * 1.5} rank={i % (grid.columns * 2)} />)}
    </View>
  );
});

/** Une panne se dit, et se retente : jamais « rien ici » quand on n'a pas pu lire. */
export const PageTrouble = memo(function PageTrouble({ onRetry, busy }: { onRetry: () => void; busy?: boolean }) {
  const { t } = useTranslation(["common", "offline", "library"]);
  const router = useRouter();
  const keeps = useCoreFeature("offline.keep");
  return (
    <Message art="sad" title={t("common:contentErrorTitle")} text={t("library:troubleHint")}>
      <Button kind="action" wide icon="arrow_clockwise-bold" busy={busy} onPress={onRetry}>{t("common:retry")}</Button>
      {keeps ? <Button wide icon="device_mobile-regular" onPress={() => router.push("/on-device")}>{t("offline:tabOnDevice")}</Button> : null}
    </Message>
  );
});

const st = StyleSheet.create({ waiting: { flexDirection: "row", flexWrap: "wrap" } });
