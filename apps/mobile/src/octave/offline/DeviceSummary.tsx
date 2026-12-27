/**
 * Octave (mobile) — en tête de « Sur cet appareil » : ce qui arrive, puis le mode hors ligne. La tenue à jour est dans les réglages
 * d'Octave : ici, la musique passe devant. Le hors ligne est au COMPTE DE L'APPAREIL : une session de profil n'en voit rien.
 */
import { memo } from "react";
import { View } from "react-native";
import { useTranslation } from "react-i18next";
import { Panel, SwitchRow } from "@/kit";
import { setManualOffline } from "@/offline/connectivityStore";
import { useConnectivity } from "@/offline/useConnectivity";
import { CellularWaitNotice } from "./CellularWaitNotice";
import { DeviceTransferCard } from "./DeviceTransferCard";
import { useOfflineSurface } from "./musicOfflineContext";
import { useKeptTransferSummary } from "./useKeptTransfers";

export const DeviceSummary = memo(function DeviceSummary() {
  const { t } = useTranslation("musicOffline");
  const { state } = useConnectivity();
  const transfers = useKeptTransferSummary();
  const surface = useOfflineSurface();
  if (!surface.visible) return null;
  // Le réseau est perdu : le mode est imposé, l'interrupteur le dit sans se laisser éteindre.
  const forced = state === "offline-auto";
  const on = forced || state === "offline-manual";
  return (
    <View>
      <CellularWaitNotice />
      <DeviceTransferCard summary={transfers} />
      <Panel>
        <SwitchRow title={t("mode.label")} note={t(forced ? "mode.forced" : on ? "mode.on" : "mode.off")} on={on} disabled={forced} onChange={setManualOffline} />
      </Panel>
    </View>
  );
});
