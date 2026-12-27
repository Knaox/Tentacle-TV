import { useCallback, useEffect, useRef, useState } from "react";
import { askCore, readyCoreDoor, useCoreQuery } from "@tentacle-tv/api-client";
import type { DiscoveryRecoPageView } from "@tentacle-tv/core/generated/DiscoveryRecoPageView";
import { RECO_PAGE, withoutReco } from "../recoPage";

/**
 * LA PAGE DE LA VISITE : une page recalculée derrière ne remplace jamais celle qu'on parcourt. Le moteur dit quoi faire de
 * chaque page servie ; si elle apporte du nouveau, elle attend, et « Nouvelles suggestions » la propose. Un titre écarté,
 * lui, s'en va tout de suite.
 */
export function useRecoVisit() {
  const query = useCoreQuery(RECO_PAGE);
  const served = query.data;
  const [shown, setShown] = useState<DiscoveryRecoPageView | null>(served ?? null);
  const [pending, setPending] = useState<DiscoveryRecoPageView | null>(null);
  const latest = useRef(shown);
  latest.current = shown;
  /** Tirer pour rafraîchir : la page relue se montre, on l'a demandée. */
  const adopt = useRef(false);

  useEffect(() => {
    if (!served || served === latest.current) return undefined;
    const take = () => { setShown(served); setPending(null); };
    const door = readyCoreDoor();
    if (!latest.current || adopt.current || !door) {
      adopt.current = false;
      take();
      return undefined;
    }
    let gone = false;
    void askCore(door, { domain: "discovery", type: "recoServedPage", shown: latest.current, served, arriving: false }).then((reply) => {
      if (gone) return;
      if (!reply.ok || reply.data.verdict === "adopt") take();
      else if (reply.data.verdict === "hold") {
        if (reply.data.hasNew) setPending(served);
        else if (reply.data.page) { setShown(reply.data.page); setPending(null); }
      }
    });
    return () => { gone = true; };
  }, [served]);

  const { reload } = query;
  const refresh = useCallback(() => {
    adopt.current = true;
    return reload();
  }, [reload]);
  const showPending = useCallback(() => {
    setShown((was) => pending ?? was);
    setPending(null);
  }, [pending]);
  /** « Ne plus me proposer » : le titre sort de l'écran sans attendre. */
  const drop = useCallback((key: string) => setShown((was) => (was ? withoutReco(was, key) : was)), []);
  return { page: shown, status: query.status, code: query.code, refresh, newer: pending !== null, showPending, drop };
}
