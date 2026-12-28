/** HORS LIGNE : ce que cet appareil garde, quand il le transfère, et comment il le dit. Tout est à cet appareil. */
import { useCallback, useState } from "react";
import { Linking } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useConfirm } from "@/family/page/ConfirmSheet";
import { useOfflineList } from "@/hooks/offline/useOfflineList";
import { useOfflineVisibility } from "@/hooks/offline/useOfflineVisibility";
import { Caption, Panel, Row, SwitchRow } from "@/kit";
import { setManualOffline } from "@/offline/connectivityStore";
import { SpaceGauge } from "@/offline/device/SpaceGauge";
import { useDeviceView } from "@/offline/device/useDeviceView";
import { LIVE_IS_NOTICE } from "@/offline/live/liveSurface";
import { setLiveTransfers, setNotifyReady, useLiveTransfers, useNotifyReady } from "@/offline/deviceSettings";
import { removeOfflineEntry } from "@/offline/engineApi";
import { setBackgroundTransfers, setWifiOnly, useBackgroundTransfers, useWifiOnly } from "@/offline/settings";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { ensureNotificationPermission } from "@/services/pushNotifications";
import { useAppSession } from "@/session/useAppSession";
import type { SectionProps } from "./SectionBody";

export function OfflineSection({ has }: SectionProps) {
  const { t } = useTranslation(["offline", "nav", "settingsMobile"]);
  const router = useRouter();
  const { ready, active } = useOfflineVisibility();
  const offline = useOfflineMode();
  const count = [t("offline:countTitles", { count: ready + active }), active > 0 ? t("offline:countActive", { count: active }) : null].filter(Boolean).join(", ");
  return (
    <>
      <Panel>
        {has("offlineTitles") ? <Row title={t("offline:myOfflineTitles")} note={count} onPress={() => router.push("/on-device")} /> : null}
        {has("goOffline") || offline ? <SwitchRow title={t("nav:goOffline")} note={t("offline:goOfflineHint")} on={offline} onChange={setManualOffline} /> : null}
      </Panel>
      {has("offlineSpace") ? (
        <>
          <Caption>{t("offline:sectionSpace")}</Caption>
          <Space />
        </>
      ) : null}
      {has("wifiOnly") ? (
        <>
          <Caption>{t("offline:sectionTransfers")}</Caption>
          <TransferPanel has={has} />
        </>
      ) : null}
      {has("removeAllOffline") ? <RemoveAll /> : null}
    </>
  );
}

function Space() {
  const { data } = useDeviceView();
  return data ? <Panel loose style={{ paddingTop: 0 }}><SpaceGauge view={data} /></Panel> : null;
}

/** Les réglages des transferts ; aussi ceux des pages musicales, qui gardent dans le même espace. */
export function TransferPanel({ has }: Pick<SectionProps, "has">) {
  const { t } = useTranslation(["offline", "settingsMobile"]);
  const cellular = !useWifiOnly();
  const behind = useBackgroundTransfers();
  const notify = useNotifyReady();
  const live = useLiveTransfers();
  // Ce que le système vient de refuser : la ligne le dit, et mène à ses réglages.
  const [denied, setDenied] = useState<"notify" | "live" | null>(null);
  const setNotify = useCallback(async (on: boolean) => {
    const granted = !on || await ensureNotificationPermission();
    setDenied(granted ? null : "notify");
    setNotifyReady(on && granted);
  }, []);
  const setLive = useCallback(async (on: boolean) => {
    setLiveTransfers(on);
    // Sur Android, le suivi EST une notification ; refusée, le réglage reste, elle est seulement invisible.
    if (on && LIVE_IS_NOTICE) setDenied(await ensureNotificationPermission() ? null : "live");
  }, []);
  return (
    <Panel>
      <SwitchRow title={t("offline:wifiOnly")} note={t("offline:wifiOnlyDesc")} on={cellular} onChange={(on) => setWifiOnly(!on)} />
      {has("backgroundTransfers") ? <SwitchRow title={t("offline:backgroundTransfers")} note={t("offline:backgroundTransfersDesc")} on={behind} onChange={setBackgroundTransfers} /> : null}
      {has("notifyReady") ? <SwitchRow title={t("offline:notifyReady")} note={t("offline:notifyReadyDesc")} on={notify} onChange={(on) => void setNotify(on)} /> : null}
      {has("liveTransfers") ? <SwitchRow title={t("settingsMobile:offline.liveTransfers")} note={t("settingsMobile:offline.liveTransfersHint")} on={live} onChange={(on) => void setLive(on)} /> : null}
      {denied ? (
        <Row
          title={t(denied === "notify" ? "offline:notifyReadyDenied" : "settingsMobile:offline.liveTransfersDenied")} icon="warning_circle-regular"
          onPress={() => void Linking.openSettings()}
        />
      ) : null}
    </Panel>
  );
}

function RemoveAll() {
  const { t } = useTranslation("offline");
  const { userId } = useAppSession();
  const { data: entries } = useOfflineList(userId);
  const { ask, sheet } = useConfirm();
  const remove = async () => {
    if (userId) for (const entry of entries ?? []) await removeOfflineEntry(userId, entry.id).catch(() => undefined);
    return { ok: true };
  };
  return (
    <>
      <Panel style={{ marginTop: 14 }}>
        <Row
          title={t("removeAll")} danger plain disabled={!entries?.length}
          onPress={() => ask({ title: t("removeAllConfirmTitle"), text: t("removeAllConfirmMessage"), action: t("removeAll"), run: remove })}
        />
      </Panel>
      {sheet}
    </>
  );
}
