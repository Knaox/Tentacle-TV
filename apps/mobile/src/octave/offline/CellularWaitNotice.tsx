/**
 * Octave (mobile) — des titres attendent le Wi-Fi (`cellularWaitRule.ts`) : pourquoi rien n'avance, et le toucher pour que la file
 * parte sur les données mobiles (le réglage de l'appareil, partagé avec Tentacle). Jamais une erreur.
 */
import { memo } from "react";
import { useTranslation } from "react-i18next";
import { Panel, Row } from "@/kit";
import { setWifiOnly } from "@/offline/settings";
import { useTransferWait } from "@/offline/transferGate";
import { cellularWaitCount } from "./cellularWaitRule";
import { useKeptShown } from "./useKeptMusic";

const enable = () => setWifiOnly(false);

export const CellularWaitNotice = memo(function CellularWaitNotice() {
  const { t } = useTranslation("offline");
  const { tracks } = useKeptShown();
  if (cellularWaitCount(tracks, useTransferWait() === "wifi") === 0) return null;
  return <Panel style={APART}><Row title={t("cellularOffNotice")} note={t("cellularOffEnable")} icon="wifi_slash-regular" plain onPress={enable} /></Panel>;
});

const APART = { marginBottom: 14 } as const;
