/**
 * UNE VUE À L'ÉCRAN. Le moteur la lit, la borne, la range et la surveille ; ici on la tient tant que l'écran est devant, et
 * on la lâche dès qu'il ne l'est plus : rien ne se relit pour personne, ni sous une autre page, ni en arrière-plan.
 *
 * Déjà vue, elle est là tout de suite (`viewKept`), puis la fraîche la remplace. Un onglet, un filtre, une période partent
 * sans attendre le précédent ; seule la dernière réponse compte, et la vue d'avant reste montrée entre-temps. Une relecture
 * ne remplace que les morceaux qui changent (`replaceEqualDeep`) : le reste ne se redessine pas.
 *
 * Ce qui vient de la mémoire se DIT : `pane.fresh` reste faux jusqu'à la réponse de l'extension. Un geste qui dépend d'elle
 * (demander ce qui l'a peut-être déjà été) l'attend.
 */
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import { replaceEqualDeep } from "@tanstack/react-query";
import { askOrRefuse, useCoreEvent, useCoreScreenActive } from "@tentacle-tv/api-client";
import { useAppInFront } from "@/core/appInFront";
import type { ViewAddress, ViewDocument, ViewState, ViewValue } from "../types";
import { refusalOf, useViewClient } from "./client";
import { whenReleased } from "./held";
import { createPane, type PaneStore } from "./paneStore";
import { AGAIN_MS, RETRY_MS } from "./patience";
import { withPictures } from "./pictures";
import { isWarm, keepSeen, seenOf, stateKey } from "./seenStates";

export interface OpenView {
  doc: ViewDocument | null;
  /** La même, lue hors d'un rendu. */
  latest: () => ViewDocument | null;
  /** Le code du refus, quand la vue ne s'est jamais lue. */
  code: string | null;
  pane: PaneStore;
  /** Change des clés de l'état ; `values` : des valeurs de champ, que le moteur met en texte. */
  restate: (set: ViewState, values?: Record<string, ViewValue>) => void;
  /** Un état voisin, tel qu'on l'a vu ou lu d'avance ; `null` : pas encore. */
  peek: (set: ViewState) => ViewDocument | null;
  /** Ce qui est montré est AUSSI cet état-là : une page ouverte sans date est celle d'aujourd'hui, on y reviendra par sa date. */
  alias: (set: ViewState) => void;
  /** Lit d'avance un état voisin : on y passera sans attendre. */
  warm: (set: ViewState) => void;
  /** Relit ; `fresh` : à la suite d'un geste, l'extension ne sert pas une copie gardée. */
  refresh: (fresh?: boolean) => Promise<void>;
  retry: () => void;
}

/** Ces refus-là ne changeront pas d'eux-mêmes. */
const FINAL: ReadonlySet<string> = new Set(["view_forbidden", "view_not_found"]);
const SILENT = "server_unavailable";
/** Une vue quittée depuis plus longtemps n'est plus sûre. */
const STALE_MS = 60_000;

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

  const live = useRef({ name, handle: null as number | null, state: address?.state ?? {}, asked: 0, arrived: false, left: 0, tries: 0, quiet: false, shown: null as ViewDocument | null, drop: () => undefined as void });
  if (live.current.name !== name) {
    live.current = { ...live.current, name, state: address?.state ?? {}, asked: live.current.asked + 1, arrived: false, tries: 0 };
  }
  const arrival = useRef(onArrival);
  arrival.current = onArrival;

  const view = address ? JSON.stringify([address.pluginId, address.path, client]) : "";
  const show = useCallback((next: ViewDocument, fresh = true) => {
    const before = live.current.shown;
    const merged = before ? replaceEqualDeep(before, next) as ViewDocument : next;
    live.current.shown = merged;
    // Un autre état : les pages suivantes, la sélection et les replis d'avant n'ont plus d'objet.
    if (before && merged.state !== before.state) pane.set({ more: {}, picking: null });
    if (fresh && view) keepSeen(stateKey(view, merged.state), merged);
    if (pane.get().fresh !== fresh) pane.set({ fresh });
    setDoc(merged);
    setCode(null);
  }, [pane, view]);

  useEffect(() => {
    if (!address || !active) return undefined;
    const mine = live.current;
    const from: ViewAddress = { ...address, state: mine.state };
    let gone = false;
    let later: ReturnType<typeof setTimeout> | undefined;
    let known = mine.shown !== null && mine.arrived;
    // Un essai que personne n'a demandé : ce qui est montré ne bouge pas avant la réponse.
    const { quiet } = mine;
    mine.quiet = false;
    // Quittée depuis un moment, elle a pu changer : elle se montre, et ce qu'elle offre attend sa relecture.
    if (!quiet && (!known || Date.now() - mine.left > STALE_MS) && pane.get().fresh) pane.set({ fresh: false });
    if (!known && !quiet) {
      void askOrRefuse({ ...ask(from), type: "viewKept", client }).then(async (kept) => {
        if (!kept || gone || known) return;
        const ready = await withPictures(kept);
        if (!gone && !known) show(ready, false);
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
    }).catch((error: unknown) => {
      if (gone) return;
      // Pas de réponse : ce qu'on en savait reste, et ses gestes repartent ; c'est l'extension qui dira non.
      const why = refusalOf(error);
      if (live.current.shown) pane.set({ fresh: true });
      // L'app s'ouvre (une notification touchée, un lien) : la séance ou le réseau n'y sont pas encore. On n'annonce une panne qu'après.
      else if (mine.tries < RETRY_MS.length && !FINAL.has(why)) { later = setTimeout(() => setTurn((n) => n + 1), RETRY_MS[mine.tries++]); return; }
      else setCode(why);
      // Le serveur se tait : la vue fraîche viendra d'elle-même à son retour.
      if (why === SILENT) later = setTimeout(() => { mine.quiet = true; setTurn((n) => n + 1); }, AGAIN_MS);
    });
    return () => {
      gone = true;
      clearTimeout(later);
      mine.left = Date.now();
      mine.drop();
      const { handle } = mine;
      mine.handle = null;
      if (handle !== null) void askOrRefuse({ domain: "extensions", type: "viewUnwatch", handle }).catch(() => undefined);
    };
    // `name` porte l'adresse et ce que l'app dit d'elle.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [name, active, turn, show, pane]);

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

  const landing = useRef(0);
  useLayoutEffect(() => { if (landing.current !== 0 && landing.current === live.current.asked) { landing.current = 0; pane.set({ wanted: null }); } }, [doc, pane]);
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
      if (!next) { pane.set({ wanted: null, fresh: true }); return; }
      live.current.state = next.state;
      // L'état voulu s'efface APRÈS que la vue s'est posée : un instant plus tôt, l'écran repasserait par celui d'avant.
      const before = live.current.shown;
      show(next);
      if (live.current.shown === before) pane.set({ wanted: null }); else landing.current = asked;
    };
    const seen = seenOf(stateKey(view, state));
    if (seen) show(seen, false);
    if (mine.handle === null) { setTurn((n) => n + 1); pane.set({ wanted: null }); return; }
    const { handle } = mine;
    // Un état déjà vu se montre tout de suite ; la réponse le remplace.
    if (address && !seen && Object.keys(values).length === 0) {
      void askOrRefuse({ domain: "extensions", type: "viewKept", pluginId: address.pluginId, path: address.path, state, client }).then(async (kept) => {
        const ready = kept ? await withPictures(kept) : null;
        if (ready && !answered && asked === live.current.asked) show(ready, false);
      }).catch(() => undefined);
    }
    void askOrRefuse({ domain: "extensions", type: "viewRestate", handle, state, values }).then(withPictures).then(settle, () => {
      settle(null);
      // Sans réseau, un état déjà vu reste montré : le moteur, lui, est resté au précédent. On le lui redit plus tard.
      if (seen) setTimeout(() => { if (asked === live.current.asked && live.current.handle === handle) again.current({}); }, AGAIN_MS);
    });
    // `name` porte l'adresse et ce que l'app dit d'elle.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [pane, show, name]);
  const again = useRef(restate);
  again.current = restate;

  const near = useCallback((set: ViewState) => ({ ...(live.current.shown?.state ?? live.current.state), ...set }), []);
  const peek = useCallback((set: ViewState) => seenOf(stateKey(view, near(set))), [view, near]);
  const alias = useCallback((set: ViewState) => { if (live.current.shown && pane.get().fresh) keepSeen(stateKey(view, near(set)), live.current.shown); }, [view, near, pane]);
  const warming = useRef(new Set<string>());
  const warm = useCallback((set: ViewState) => {
    const state = near(set);
    const key = stateKey(view, state);
    if (!address || isWarm(key) || warming.current.has(key)) return;
    warming.current.add(key);
    void askOrRefuse({ domain: "extensions", type: "viewOpen", pluginId: address.pluginId, path: address.path, state, client }).then(withPictures)
      .then((ready) => { keepSeen(key, ready); pane.set({ warmed: pane.get().warmed + 1 }); }, () => undefined)
      .finally(() => { warming.current.delete(key); });
    // `view` porte l'adresse et ce que l'app dit d'elle.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [view, near, pane]);

  const latest = useCallback(() => live.current.shown, []);
  const refresh = useCallback(async (fresh = false) => {
    const { handle } = live.current;
    if (handle === null) { setTurn((n) => n + 1); return; }
    await askOrRefuse({ domain: "extensions", type: "viewRefresh", handle, fresh }).catch(() => undefined);
  }, []);
  const retry = useCallback(() => { live.current.tries = 0; setCode(null); setTurn((n) => n + 1); }, []);

  return useMemo(() => ({ doc, latest, code, pane, restate, peek, alias, warm, refresh, retry }), [doc, latest, code, pane, restate, peek, alias, warm, refresh, retry]);
}
