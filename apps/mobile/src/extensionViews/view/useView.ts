/**
 * UNE VUE À L'ÉCRAN. Le moteur la lit, la borne, la range et la surveille ; ici on la tient tant que l'écran est devant, et
 * on la lâche dès qu'il ne l'est plus : rien ne se relit pour personne, ni sous une autre page, ni en arrière-plan.
 *
 * Déjà vue, elle est là tout de suite (`viewKept`), puis la fraîche la remplace. Un onglet, un filtre, une période partent
 * sans attendre le précédent ; seule la dernière réponse compte, et la vue d'avant reste montrée entre-temps. Une relecture
 * ne remplace que les morceaux qui changent (`replaceEqualDeep`) : le reste ne se redessine pas.
 */
import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { replaceEqualDeep } from "@tanstack/react-query";
import { askOrRefuse, useCoreEvent, useCoreScreenActive } from "@tentacle-tv/api-client";
import { useAppInFront } from "@/core/appInFront";
import type { ViewAddress, ViewDocument, ViewState, ViewValue } from "../types";
import { refusalOf, useViewClient } from "./client";
import { whenReleased } from "./held";
import { createPane, type PaneStore } from "./paneStore";
import { withPictures } from "./pictures";

export interface OpenView {
  doc: ViewDocument | null;
  /** Le code du refus, quand la vue ne s'est jamais lue. */
  code: string | null;
  pane: PaneStore;
  /** Change des clés de l'état ; `values` : des valeurs de champ, que le moteur met en texte. */
  restate: (set: ViewState, values?: Record<string, ViewValue>) => void;
  /** Relit ; `fresh` : à la suite d'un geste, l'extension ne sert pas une copie gardée. */
  refresh: (fresh?: boolean) => Promise<void>;
  retry: () => void;
}

const ask = (address: ViewAddress) => ({ domain: "extensions", pluginId: address.pluginId, path: address.path, state: address.state }) as const;

/** `onArrival` : la première vue fraîche vient d'arriver, une fois (un lien profond qui ouvre une fiche). */
export function useView(address: ViewAddress | null, onArrival?: (doc: ViewDocument) => void): OpenView {
  const client = useViewClient();
  const front = useAppInFront();
  const active = useCoreScreenActive() && front;
  const [pane] = useState(createPane);
  const [doc, setDoc] = useState<ViewDocument | null>(null);
  const [code, setCode] = useState<string | null>(null);
  const [turn, setTurn] = useState(0);
  const name = address ? JSON.stringify([address.pluginId, address.path, address.state, client.lang, client.screen]) : null;

  const live = useRef({ name, handle: null as number | null, state: address?.state ?? {}, asked: 0, arrived: false, shown: null as ViewDocument | null, drop: () => undefined as void });
  if (live.current.name !== name) {
    live.current = { ...live.current, name, state: address?.state ?? {}, asked: live.current.asked + 1, arrived: false };
  }
  const arrival = useRef(onArrival);
  arrival.current = onArrival;

  const show = useCallback((next: ViewDocument) => {
    const before = live.current.shown;
    const merged = before ? replaceEqualDeep(before, next) as ViewDocument : next;
    live.current.shown = merged;
    // Un autre état : les pages suivantes, la sélection et les replis d'avant n'ont plus d'objet.
    if (before && merged.state !== before.state) pane.set({ more: {}, picking: null });
    setDoc(merged);
    setCode(null);
  }, [pane]);

  useEffect(() => {
    if (!address || !active) return undefined;
    const mine = live.current;
    const from: ViewAddress = { ...address, state: mine.state };
    let gone = false;
    let known = mine.shown !== null && mine.arrived;
    if (!known) {
      void askOrRefuse({ ...ask(from), type: "viewKept", client }).then(async (kept) => {
        if (!kept || gone || known) return;
        const ready = await withPictures(kept);
        if (!gone && !known) show(ready);
      }).catch(() => undefined);
    }
    askOrRefuse({ ...ask(from), type: "viewWatch", client }).then(async ({ handle, view }) => {
      if (gone) { void askOrRefuse({ domain: "extensions", type: "viewUnwatch", handle }).catch(() => undefined); return; }
      mine.handle = handle;
      const ready = await withPictures(view);
      known = true;
      if (gone) return;
      const first = !mine.arrived;
      mine.arrived = true;
      mine.drop = whenReleased(() => show(ready));
      if (first) arrival.current?.(ready);
    }).catch((error: unknown) => { if (!gone && !live.current.shown) setCode(refusalOf(error)); });
    return () => {
      gone = true;
      mine.drop();
      const { handle } = mine;
      mine.handle = null;
      if (handle !== null) void askOrRefuse({ domain: "extensions", type: "viewUnwatch", handle }).catch(() => undefined);
    };
    // `name` porte l'adresse et ce que l'app dit d'elle.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [name, active, turn, show]);

  useCoreEvent("extensions", "viewUpdated", ({ handle, view }) => {
    const mine = live.current;
    // Un changement d'état est en vol : cette vue est déjà celle d'avant.
    if (handle !== mine.handle || pane.get().wanted) return;
    void withPictures(view).then((ready) => { if (live.current.handle === handle && !pane.get().wanted) mine.drop = whenReleased(() => show(ready)); });
  });
  useCoreEvent("extensions", "viewLost", ({ handle, code: why }) => {
    if (handle !== live.current.handle) return;
    // Lâchée parce que trop de vues étaient ouvertes : on se ré-abonne. Une panne : la dernière vue reste, on réessaiera.
    live.current.handle = null;
    if (why === "view_evicted" || why === "view_not_watched") setTurn((n) => n + 1);
  });

  const restate = useCallback((set: ViewState, values: Record<string, ViewValue> = {}) => {
    const mine = live.current;
    const state = { ...(pane.get().wanted ?? mine.shown?.state ?? mine.state), ...set };
    const asked = ++mine.asked;
    mine.state = state;
    pane.set({ wanted: state });
    let answered = false;
    const settle = (next: ViewDocument | null) => {
      if (asked !== live.current.asked) return;
      answered = true;
      pane.set({ wanted: null });
      if (next) { live.current.state = next.state; show(next); }
    };
    if (mine.handle === null) { setTurn((n) => n + 1); pane.set({ wanted: null }); return; }
    const { handle } = mine;
    // Un état déjà vu se montre tout de suite ; la réponse le remplace.
    if (address && Object.keys(values).length === 0) {
      void askOrRefuse({ domain: "extensions", type: "viewKept", pluginId: address.pluginId, path: address.path, state, client }).then(async (kept) => {
        const ready = kept ? await withPictures(kept) : null;
        if (ready && !answered && asked === live.current.asked) show(ready);
      }).catch(() => undefined);
    }
    void askOrRefuse({ domain: "extensions", type: "viewRestate", handle, state, values }).then(withPictures).then(settle, () => settle(null));
    // `name` porte l'adresse et ce que l'app dit d'elle.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [pane, show, name]);

  const refresh = useCallback(async (fresh = false) => {
    const { handle } = live.current;
    if (handle === null) { setTurn((n) => n + 1); return; }
    await askOrRefuse({ domain: "extensions", type: "viewRefresh", handle, fresh }).catch(() => undefined);
  }, []);
  const retry = useCallback(() => { setCode(null); setTurn((n) => n + 1); }, []);

  return useMemo(() => ({ doc, code, pane, restate, refresh, retry }), [doc, code, pane, restate, refresh, retry]);
}
