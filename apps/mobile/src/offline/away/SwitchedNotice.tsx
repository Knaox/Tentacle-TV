import { useEffect, useRef } from "react";
import { useSegments } from "expo-router";
import { useTranslation } from "react-i18next";
import { useConnectivityNotice } from "@tentacle-tv/api-client";
import { toast } from "@/kit/shell";
import { useReportStartupOverlay } from "@/startup/useStartupOverlay";
import { useKeepingHere } from "../rights/useOfflineOwner";
import { clearAccountFallbackNotice, useAccountFallbackNotice } from "../rights/accountFallbackNotice";
import { useConnectivity } from "../useConnectivity";

/** Le temps de lire deux lignes. */
const READ_MS = 5_000;

/**
 * Le passage hors ligne, DIT, jamais un voile : l'app est déjà sur ce que l'appareil garde. Un avis bref, une fois par
 * bascule ou quand la cause change. Jamais quand on l'a choisi. Pendant un film il attend la sortie : le lecteur a ses
 * propres mots. Une session de profil revenue au compte de l'appareil le dit à la place.
 */
export function SwitchedNotice() {
  const { t } = useTranslation(["errors", "offline"]);
  const keeping = useKeepingHere();
  const { state, reason, copy } = useConnectivity();
  const notice = useConnectivityNotice(state === "offline-auto", reason);
  const [root] = useSegments();
  const back = useAccountFallbackNotice();
  useReportStartupOverlay("connectivity", notice ? "active" : "quiet");
  const said = useRef<unknown>(null);
  const watching = root === "watch";
  useEffect(() => {
    if (!notice || !copy || watching || said.current === notice.occasion) return;
    said.current = notice.occasion;
    const cause = t(copy.titleKey);
    const text = back !== null
      ? back ? t("offline:accountFallback", { name: back }) : t("offline:accountFallbackUnnamed")
      : keeping ? t("offline:switchedText", { cause }) : t("offline:switchedAlone", { cause });
    toast({ text, icon: notice.kind === "device" ? "wifi_slash-regular" : "cloud_slash-regular", duration: READ_MS });
    clearAccountFallbackNotice();
    notice.done();
  }, [notice, copy, watching, back, keeping, t]);
  return null;
}
