import { useEffect } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { Button, Title, Txt } from "@/kit";
import { Sheet, SheetBody } from "@/kit/shell";
import type { OfflineNetworkType } from "@tentacle-tv/core/generated/OfflineNetworkType";
import { setManualOffline } from "./connectivityStore";
import { sayIfStill } from "./home/StatePanel";
import { useConnectivity } from "./useConnectivity";
import { useProbeRetry } from "./useProbeRetry";

const NETWORK_KEYS: Partial<Record<OfflineNetworkType, string>> = {
  wifi: "networkWifi",
  cellular: "networkCellular",
  none: "networkNone",
  other: "networkOther",
};

/** Pourquoi l'app est hors ligne, quel réseau a le téléphone, et les sorties : réessayer, rester ainsi, repasser en ligne. */
export function ConnectivitySheet({ visible, onClose }: { visible: boolean; onClose: () => void }) {
  const { t } = useTranslation(["offline", "downloads", "errors"]);
  const { state, reachable, copy, networkType } = useConnectivity();
  const { isChecking, retry } = useProbeRetry();
  const manual = state === "offline-manual";
  const offline = manual || state === "offline-auto";
  // Le retour en ligne ferme la feuille : il n'y a plus rien à y dire.
  useEffect(() => {
    if (visible && !offline) onClose();
  }, [visible, offline, onClose]);
  const choose = (on: boolean) => () => {
    onClose();
    setManualOffline(on);
  };
  const network = NETWORK_KEYS[networkType];
  const cause = manual
    ? `${t("downloads:offlineManualEnabled")} ${t(reachable ? "downloads:offlineServerReachable" : "downloads:offlineServerUnreachable")}`
    : copy ? `${t(copy.titleKey)}. ${t(copy.hintKey)}` : t("offline:silentText");
  return (
    <Sheet visible={visible} onClose={onClose} label={t("downloads:offlinePopoverTitle")}>
      <SheetBody>
        <Title size="card">{t("downloads:offlinePopoverTitle")}</Title>
        <Txt tone="ink2" style={st.text}>{cause}</Txt>
        {network ? <Txt kind="note" tone="ink3" style={st.note}>{t("offline:networkLabel", { type: t(`offline:${network}`) })}</Txt> : null}
        {manual ? null : <Txt kind="note" tone="ink3" style={st.note}>{t("downloads:offlineAutoHint")}</Txt>}
        <View style={st.gestures}>
          {manual ? (
            <Button kind="action" wide icon="wifi_high-regular" onPress={choose(false)}>{t("offline:backOnline")}</Button>
          ) : (
            <>
              <Button kind="action" wide busy={isChecking} icon="arrow_clockwise-bold" onPress={() => void retry().then(() => sayIfStill(t("offline:stillSilent")))}>{t("offline:retry")}</Button>
              <Button wide onPress={choose(true)}>{t("downloads:offlineStayOffline")}</Button>
            </>
          )}
        </View>
      </SheetBody>
    </Sheet>
  );
}

const st = StyleSheet.create({
  text: { marginTop: 8 },
  note: { marginTop: 8 },
  gestures: { marginTop: 20, gap: 10 },
});
