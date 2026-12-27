/**
 * Le serveur ne répond pas : on n'y reste jamais bloqué. Réessayer ; continuer hors ligne, si le compte de l'appareil garde
 * ici un titre (le moteur en décide) ; se déconnecter ; changer de serveur.
 */
import { useCallback, useState } from "react";
import { ScrollView, StyleSheet } from "react-native";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { useCoreQuery } from "@tentacle-tv/api-client";
import { Button, Gutter, Message } from "@/kit";
import { useOfflineList } from "@/hooks/offline/useOfflineList";
import { useOfflineVeilActions } from "@/offline/useOfflineVeilActions";
import { useAccountUserId } from "../profiles/profileSessionState";
import { useWhoWords } from "./whoWords";

interface WhoTroubleProps {
  onRetry: () => Promise<void>;
  onLeave: () => void;
  onCancel?: () => void;
}

export function WhoTrouble({ onRetry, onLeave, onCancel }: WhoTroubleProps) {
  const { t } = useWhoWords();
  const { top, bottom } = useSafeAreaInsets();
  const { isChecking, retry, handleLogout, handleChangeServer } = useOfflineVeilActions();
  // Tant que l'app tient elle-même ses titres gardés, elle dit au moteur s'il y en a un entier.
  const { data } = useOfflineList(useAccountUserId());
  const hasContent = data === undefined ? null : data.some((entry) => entry.status === "complete");
  const exits = useCoreQuery({ domain: "family", type: "whoExits", hasContent }).data;
  const [asking, setAsking] = useState(false);
  const again = useCallback(async () => {
    setAsking(true);
    void retry();
    await onRetry();
    setAsking(false);
  }, [retry, onRetry]);
  return (
    <ScrollView contentContainerStyle={[st.page, { paddingTop: top + 40, paddingBottom: bottom + 24 }]} showsVerticalScrollIndicator={false}>
      <Gutter>
        <Message art="sad" title={t("profilePicker:unreachable.title")} text={t("profilePicker:refusal.offline")}>
          <Button kind="action" wide icon="arrow_clockwise-bold" busy={isChecking || asking} onPress={() => void again()}>{t("profilePicker:retry")}</Button>
          {exits?.goOffline ? (
            <Button wide icon="cloud_slash-regular" hint={t("profilePicker:unreachable.goOfflineHint")} onPress={onLeave}>{t("profilePicker:unreachable.goOffline")}</Button>
          ) : null}
          {onCancel ? <Button wide onPress={onCancel}>{t("profilePicker:switcher.cancel")}</Button> : null}
          <Button wide icon="sign_out-regular" hint={t("profilePicker:unreachable.signOutHint")} onPress={handleLogout}>{t("profilePicker:unreachable.signOut")}</Button>
          <Button kind="quiet" wide onPress={handleChangeServer}>{t("common:changeServer")}</Button>
        </Message>
      </Gutter>
    </ScrollView>
  );
}

const st = StyleSheet.create({
  page: { flexGrow: 1, justifyContent: "center" },
});
