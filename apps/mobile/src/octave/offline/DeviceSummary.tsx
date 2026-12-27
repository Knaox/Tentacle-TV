/**
 * Octave (mobile) — en tête de « Sur cet appareil » : ce qui arrive, puis le mode hors ligne et la tenue à jour. Le hors ligne est au
 * COMPTE DE L'APPAREIL : une session de profil n'en voit rien.
 */
import { memo } from "react";
import { View } from "react-native";
import { useTranslation } from "react-i18next";
import { Panel, SwitchRow } from "@/kit";
import { setManualOffline } from "@/offline/connectivityStore";
import { useConnectivity } from "@/offline/useConnectivity";
import { octaveAutoSync } from "../settings/octaveSettings";
import { DeviceTransferCard } from "./DeviceTransferCard";
import { useOfflineSurface } from "./musicOfflineContext";
import { useKeptTransferSummary } from "./useKeptTransfers";

/** `canKeep` : le compte peut garder ; la tenue à jour a un sens. */
export const DeviceSummary = memo(function DeviceSummary({ offline, canKeep }: { offline: boolean; canKeep: boolean }) {
  const { t } = useTranslation("musicOffline");
  const autoSync = octaveAutoSync.use();
  const { state } = useConnectivity();
  const transfers = useKeptTransferSummary();
  const surface = useOfflineSurface();
  if (!surface.visible) return null;
  // Le réseau est perdu : le mode est imposé, l'interrupteur le dit sans se laisser éteindre.
  const forced = state === "offline-auto";
  const on = forced || state === "offline-manual";
  return (
    <View>
      <DeviceTransferCard summary={transfers} />
      <Panel>
        <SwitchRow title={t("mode.label")} note={t(forced ? "mode.forced" : on ? "mode.on" : "mode.off")} on={on} disabled={forced} onChange={setManualOffline} />
        {!offline && canKeep ? <SwitchRow title={t("autosync.label")} note={t("autosync.hint")} on={autoSync} onChange={octaveAutoSync.set} /> : null}
      </Panel>
    </View>
  );
});
