/** « Sur cet appareil », telle que le moteur la compose, relue pendant qu'un transfert avance. */
import { useCallback, useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useCoreEvent, useCoreQuery, useCoreScreenActive, type CoreQuery } from "@tentacle-tv/api-client";
import type { OfflineDeviceView } from "@tentacle-tv/core/generated/OfflineDeviceView";
import { freeBytes } from "../engine/deviceFiles";

/** Un octet de plus n'est pas une autre page : la place se dit à cinquante mégaoctets près. */
const STEP = 50 * 1024 * 1024;
const measured = (): number => Math.floor(freeBytes() / STEP) * STEP;
/** Des octets arrivent plusieurs fois par seconde ; la page, elle, se relit une fois. */
const EVERY_MS = 1_000;

export function useDeviceView(): CoreQuery<OfflineDeviceView> {
  const { i18n } = useTranslation();
  const [free, setFree] = useState(measured);
  const query = useCoreQuery({ domain: "offline", type: "deviceView", freeBytes: free, lang: i18n.language });
  const { reload } = query;
  const latest = useRef(reload);
  latest.current = reload;
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  // Page recouverte, ou app derrière : les octets arrivent, personne ne regarde. Elle se relit en revenant devant.
  const seen = useCoreScreenActive();
  const soon = useCallback(() => {
    if (!seen) return;
    timer.current ??= setTimeout(() => {
      timer.current = null;
      void latest.current();
    }, EVERY_MS);
  }, [seen]);
  useEffect(() => () => {
    if (timer.current !== null) clearTimeout(timer.current);
    timer.current = null;
  }, [seen]);
  useCoreEvent("offline", "progress", soon);
  // Un titre arrivé ou retiré : la place a changé.
  useCoreEvent("offline", "changed", () => setFree(measured()));
  return query;
}
