import { useCallback, useEffect, useRef, useState } from "react";
import { useIsFocused } from "@react-navigation/native";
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
  /** Arriver sur l'onglet, ou tirer pour rafraîchir : on demande la page du moment, même si elle attendait déjà. */
  const focused = useIsFocused();
  const [asked, setAsked] = useState(0);
  const newest = useRef(served);
  newest.current = served;
  useEffect(() => {
    if (!focused || !newest.current) return;
    setShown(newest.current);
    setPending(null);
  }, [focused, asked]);

  useEffect(() => {
    if (!served || served === latest.current) return undefined;
    const take = () => { setShown(served); setPending(null); };
    const door = readyCoreDoor();
    if (!latest.current || !door) {
      take();
      return undefined;
    }
    let gone = false;
    const compared = latest.current;
    void askCore(door, { domain: "discovery", type: "recoServedPage", shown: compared, served, arriving: false }).then((reply) => {
      // Entre-temps, tirer a pu montrer la page neuve : la réponse parle d'une page qui n'est plus à l'écran.
      if (gone || latest.current !== compared) return;
      if (!reply.ok || reply.data.verdict === "adopt") take();
      else if (reply.data.verdict === "hold") {
        if (reply.data.hasNew) setPending(served);
        else if (reply.data.page) { setShown(reply.data.page); setPending(null); }
      }
    });
    return () => { gone = true; };
  }, [served]);

  const { reload } = query;
  const refresh = useCallback(async () => {
    await reload();
    setAsked((count) => count + 1);
  }, [reload]);
  const showPending = useCallback(() => {
    setShown((was) => pending ?? was);
    setPending(null);
  }, [pending]);
  /** « Ne plus me proposer » : le titre sort de l'écran sans attendre. */
  const drop = useCallback((key: string) => setShown((was) => (was ? withoutReco(was, key) : was)), []);
  return { page: shown, status: query.status, code: query.code, refresh, newer: pending !== null, showPending, drop };
}
