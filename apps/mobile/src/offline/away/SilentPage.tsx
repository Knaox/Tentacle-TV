import { useMemo } from "react";
import { StyleSheet, View } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { Button, Gutter, Message, TextLink, useKitSize } from "@/kit";
import { ScreenScroll } from "@/kit/navigation";
import { setManualOffline } from "../connectivityStore";
import { sayIfStill } from "../home/StatePanel";
import { useKeepingHere } from "../rights/useOfflineOwner";
import { useConnectivity } from "../useConnectivity";
import { useOfflineVeilActions } from "../useOfflineVeilActions";

/**
 * Hors ligne, et rien à regarder ni à écouter ici (la musique seule : `home/MusicOnly`). Le serveur ne répond pas : on dit
 * pourquoi, on réessaie, on peut changer de serveur ou se déconnecter. Choisi à la main : repasser en ligne. Ouverte en
 * ligne depuis « Sur cet appareil » : le mode d'emploi.
 */
export function SilentPage({ standalone = false }: { standalone?: boolean }) {
  const { t } = useTranslation(["offline", "errors", "common"]);
  const router = useRouter();
  const { pad } = useKitSize();
  const { state, copy, reason } = useConnectivity();
  const { isChecking, retry, handleLogout, handleChangeServer } = useOfflineVeilActions();
  const keeping = useKeepingHere();
  const auto = state === "offline-auto";
  const manual = state === "offline-manual";
  const words = useMemo(() => {
    if (manual) return { title: t("offline:manualEmptyTitle"), text: t("offline:manualEmptyText") };
    if (!auto) return { title: t("offline:emptyTitle"), text: t("offline:emptyMessage") };
    // Le réseau du téléphone n'est pas une panne du serveur : on nomme le bon.
    const cause = reason === "network" ? t("offline:silentNoNetwork") : copy ? `${t(copy.titleKey)}. ${t(copy.hintKey)}` : t("offline:silentText");
    return { title: t("offline:silentTitle"), text: keeping ? `${cause} ${t("offline:silentNothing")}` : cause };
  }, [manual, auto, reason, copy, keeping, t]);
  return (
    <ScreenScroll belowHeader>
      <Gutter style={pad ? st.pad : st.phone}>
        <Message art={auto ? "sad" : "mascot"} title={words.title} text={words.text}>
          {auto ? <Button kind="action" wide busy={isChecking} icon="arrow_clockwise-bold" onPress={() => void retry().then(() => sayIfStill(t("offline:stillSilent")))}>{t("offline:retry")}</Button> : null}
          {manual ? <Button kind="action" wide icon="wifi_high-regular" onPress={() => setManualOffline(false)}>{t("offline:backOnline")}</Button> : null}
          {!auto && !manual ? <Button wide onPress={() => (standalone ? router.back() : router.push("/libraries"))}>{t(standalone ? "common:back" : "offline:emptyBrowse")}</Button> : null}
          {auto ? (
            <View style={st.exits}>
              <TextLink label={t("common:changeServer")} onPress={handleChangeServer}>{t("common:changeServer")}</TextLink>
              <TextLink label={t("common:offlineLogout")} onPress={handleLogout}>{t("common:offlineLogout")}</TextLink>
            </View>
          ) : null}
        </Message>
      </Gutter>
    </ScreenScroll>
  );
}

const st = StyleSheet.create({
  phone: { paddingTop: 24 },
  pad: { paddingTop: 90 },
  exits: { flexDirection: "row", flexWrap: "wrap", gap: 22, marginTop: 12 },
});
