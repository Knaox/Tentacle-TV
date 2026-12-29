import { useEffect, useState } from "react";
import { useSegments } from "expo-router";
import { useTranslation } from "react-i18next";
import { toast } from "@/kit/shell";
import { useReportStartupOverlay } from "@/startup/useStartupOverlay";
import { useKeepingHere } from "../rights/useOfflineOwner";
import { clearAccountFallbackNotice, useAccountFallbackNotice } from "../rights/accountFallbackNotice";
import { useConnectivity } from "../useConnectivity";

/** Le temps de lire deux lignes. */
const READ_MS = 5_000;

/**
 * Le passage hors ligne, DIT, jamais un voile : l'app est déjà sur ce que l'appareil garde. Un avis bref, une fois par
 * bascule ou quand la cause change (`occasion`, comptée par le moteur). Jamais quand on l'a choisi. Pendant un film il
 * attend la sortie : le lecteur a ses propres mots. Une session de profil revenue au compte de l'appareil le dit à la place.
 */
export function SwitchedNotice() {
  const { t } = useTranslation(["errors", "offline"]);
  const keeping = useKeepingHere();
  const { occasion, case: cause, copy } = useConnectivity();
  const [told, setTold] = useState<string | null>(null);
  const due = occasion !== null && occasion !== told;
  const [root] = useSegments();
  const back = useAccountFallbackNotice();
  useReportStartupOverlay("connectivity", due ? "active" : "quiet");
  const watching = root === "watch";
  useEffect(() => {
    if (!due || !copy || watching) return;
    setTold(occasion);
    const why = t(copy.titleKey);
    const text = back !== null
      ? back ? t("offline:accountFallback", { name: back }) : t("offline:accountFallbackUnnamed")
      : keeping ? t("offline:switchedText", { cause: why }) : t("offline:switchedAlone", { cause: why });
    toast({ text, icon: cause === "device" ? "wifi_slash-regular" : "cloud_slash-regular", duration: READ_MS });
    clearAccountFallbackNotice();
  }, [due, occasion, cause, copy, watching, back, keeping, t]);
  return null;
}
