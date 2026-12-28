/**
 * CE QUE FAIT UN GESTE d'une vue. Une seule requête part, vers une route de l'extension, et c'est le moteur qui l'envoie
 * (`viewCall`, bornée à sa racine) ; tout le reste est une destination ou un geste de l'APP. Le bouton touché dit « en
 * cours » tout de suite ; l'avis de l'extension suit, puis ce qu'elle demande ensuite.
 */
import { useCallback, useMemo, useRef, useState } from "react";
import { Linking } from "react-native";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { askOrRefuse } from "@tentacle-tv/api-client";
import type { ExtViewOpen } from "@tentacle-tv/core/generated/ExtViewOpen";
import { aimLook } from "@/kit";
import { toast, useGoToRoot } from "@/kit/shell";
import { openPlayer } from "@/player/openPlayer";
import { trailerRouteHref } from "@/trailers/trailerRoute";
import { copyToClipboard } from "@/utils/clipboard";
import { openExtensionHref } from "../pages/openExtension";
import type { ViewAction, ViewAddress, ViewDo } from "../types";
import type { OpenView } from "../view/useView";
import { whenFresh } from "../view/paneStore";
import { withPictures } from "../view/pictures";
import { coolSeen } from "../view/seenStates";
import { useViewClient } from "../view/client";
import { badgesChanged } from "../pages/badgeNews";
import { keyOfView, leadsToPage, viewHref } from "./address";
import { isOffer, markSense, sameOffer } from "./offers";
import { sow } from "./seeds";
import { runKey, type ActOptions, type ViewScope } from "./ViewScope";

export interface Pending { action: ViewAction; options: ActOptions }
export interface ViewActs {
  scope: ViewScope;
  /** Un geste qui attend sa confirmation, une note à poser, une vue en feuille. */
  confirming: Pending | null;
  settle: (values: ActOptions["values"] | null) => void;
  rating: { title: string; label: string } | null;
  rated: (changed: boolean) => void;
  sheet: ViewAddress | null;
  openSheet: (address: ViewAddress | null) => void;
}

interface Host {
  address: ViewAddress;
  view: OpenView;
  place: ViewScope["place"];
  /** Referme la feuille qui porte cette vue ; `done` : après un geste abouti, celle du dessous se relit. */
  close?: (done: boolean) => void;
}

/** Au-delà, l'extension ne répond pas : le geste part, c'est elle qui dira non. */
const OFFER_PATIENCE = 5000;
const NOTE_OK = "check-bold", NOTE_BAD = "warning_circle-bold";

export function useActs({ address, view, place, close }: Host): ViewActs {
  const { t } = useTranslation(["extensionViews", "cards"]);
  const router = useRouter();
  const goToRoot = useGoToRoot();
  const client = useViewClient();
  const [confirming, setConfirming] = useState<Pending | null>(null);
  const [rating, setRating] = useState<ViewActs["rating"]>(null);
  const [sheet, setSheet] = useState<ViewAddress | null>(null);
  const { pane, restate, refresh } = view;
  const { pluginId } = address;
  const now = useRef({ address, view, close, client, t });
  now.current = { address, view, close, client, t };

  const busy = useCallback((key: string, on: boolean) => {
    const running = new Set(pane.get().running);
    if (on) running.add(key); else running.delete(key);
    pane.set({ running });
  }, [pane]);

  const openView = useCallback((target: Pick<ExtViewOpen, "path" | "params" | "as">, action: ViewAction | null, options: ActOptions) => {
    const next: ViewAddress = { pluginId, path: target.path, state: target.params };
    const shown = now.current.address;
    // La même page dans un autre état (« Tout voir » mène à un autre onglet) : on y passe, sans en empiler une copie.
    if (place === "page" && target.as === "page" && target.path === shown.path) { restate({ ...emptied(now.current.view.doc?.state ?? {}), ...target.params }); return; }
    const zoom = action !== null && options.from !== undefined && leadsToPage(action, options.from.subject);
    if (zoom || target.as === "page" || place === "sheet") {
      if (options.from) sow(keyOfView(next), options.from.seed);
      now.current.close?.(false);
      router.push(viewHref(next, zoom));
      return;
    }
    setSheet(next);
  }, [pluginId, place, restate, router]);

  const call = useCallback(async (action: ViewAction, options: ActOptions) => {
    const todo = action.do as Extract<ViewDo, { kind: "call" }>;
    const key = runKey(options.at, action.id);
    busy(key, true);
    const { t: say } = now.current;
    try {
      const result = await askOrRefuse({
        domain: "extensions", type: "viewCall", pluginId, action: todo, values: options.values ?? {}, client: now.current.client, ...(options.ids ? { ids: options.ids } : {}),
      }).then(withPictures);
      if (result.message || !result.ok) toast({ text: result.message ?? say("callFailed"), icon: result.ok ? NOTE_OK : NOTE_BAD });
      if (!result.ok) return;
      badgesChanged();
      coolSeen();
      const then = result.after ?? todo.after;
      // Un geste abouti a pu tout changer : ce qu'on avait choisi ne vaut plus.
      if (then !== "none") pane.set({ picking: null });
      if ((then === "close" || then === "back") && now.current.close) now.current.close(true);
      else if (then === "back" || then === "close") { if (place === "page" && router.canGoBack()) router.back(); else await refresh(true); }
      else if (then === "refresh") await refresh(true);
      if (result.open) openView(result.open, null, {});
    } catch {
      toast({ text: say("callFailed"), icon: NOTE_BAD });
    } finally {
      busy(key, false);
    }
  }, [busy, openView, pane, place, pluginId, refresh, router]);

  const title = useCallback(async (action: ViewAction, options: ActOptions) => {
    const { act, title: name } = action.do as Extract<ViewDo, { kind: "title" }>;
    const { t: say } = now.current;
    if (act === "rate") { setRating({ title: name, label: action.label }); return; }
    const key = runKey(options.at, action.id);
    busy(key, true);
    try {
      if (act === "watchlist" || act === "like") {
        const { on, pending } = await askOrRefuse({ domain: "extensions", type: "viewMark", title: name, kind: act, ...markSense(action) });
        const words = act === "like" ? (pending ? "cards:favoriteOnArrivalAdded" : "cards:favoriteAdded") : (pending ? "cards:watchlistOnArrivalAdded" : "cards:watchlistAdded");
        if (on) toast({ text: say(words as "cards:watchlistAdded"), icon: NOTE_OK });
        await refresh(true);
        return;
      }
      const { itemId, mediaType, tmdbId } = await askOrRefuse({ domain: "extensions", type: "viewTitle", title: name });
      if (act === "trailer") router.push(trailerRouteHref({ target: { kind: "title", tmdbId, mediaType: mediaType === "tv" ? "tv" : "movie" } }) as never);
      else if (!itemId) toast({ text: say("notInLibrary"), icon: "info-regular" });
      else if (act === "play") openPlayer(itemId);
      else router.push(`/media/${itemId}`);
    } catch {
      toast({ text: say(act === "like" ? "cards:favoriteFailed" : act === "watchlist" ? "cards:watchlistFailed" : "callFailed"), icon: NOTE_BAD });
    } finally {
      busy(key, false);
    }
  }, [busy, refresh, router]);

  const run = useCallback((action: ViewAction, options: ActOptions) => {
    const todo = action.do;
    switch (todo.kind) {
      case "call": void call(action, options); break;
      case "view": openView(todo, action, options); break;
      case "state": restate(todo.set as Record<string, string>); break;
      case "title": void title(action, options); break;
      case "external": void Linking.openURL(todo.url).catch(() => undefined); break;
      case "copy": if (copyToClipboard(todo.text)) toast({ text: now.current.t("copied"), icon: "copy-regular" }); break;
      case "refresh": void refresh(true); break;
      case "open":
        now.current.close?.(false);
        if (todo.target.kind === "item") router.push(`/media/${todo.target.id}`);
        else openExtensionHref({ router, goToRoot }, todo.target.path, todo.target.params as Record<string, string>);
    }
  }, [call, openView, title, restate, refresh, router, goToRoot]);

  const act = useCallback((action: ViewAction, options: ActOptions = {}) => {
    const key = runKey(options.at, action.id);
    if (action.disabled || pane.get().running.has(key)) return;
    const go = (now: ViewAction) => { if (now.confirm) setConfirming({ action: now, options }); else run(now, options); };
    const opens = options.from !== undefined && leadsToPage(action, options.from.subject);
    if (opens || !isOffer(action) || pane.get().fresh) { go(action); return; }
    // Montrée de mémoire : l'offre attend ce que l'extension en dit maintenant. Elle n'y est plus : la vue vient de le dire.
    busy(key, true);
    void whenFresh(pane, OFFER_PATIENCE).then((came) => {
      busy(key, false);
      const doc = now.current.view.latest();
      const still = came && doc ? sameOffer(doc, action) : action;
      if (still) go(still);
    });
  }, [pane, run, busy]);

  const aim = useCallback<ViewScope["aim"]>((open, picture) => {
    if (open?.do.kind !== "view" || open.disabled) return;
    void askOrRefuse({ domain: "extensions", type: "viewOpen", pluginId, path: open.do.path, state: open.do.params, client: now.current.client }).catch(() => undefined);
    if (picture) aimLook({ id: picture, pictures: [picture] });
  }, [pluginId]);

  const more = useCallback<ViewScope["more"]>((at, next, kind) => {
    const before = pane.get().more[at] ?? { items: [], next: undefined, loading: false };
    if (before.loading) return;
    const put = (change: Partial<typeof before>) => pane.set({ more: { ...pane.get().more, [at]: { ...before, ...change } } });
    put({ loading: true });
    askOrRefuse({ domain: "extensions", type: "viewMore", pluginId, more: next, kind, client: now.current.client }).then(withPictures).then(
      (page) => put({ loading: false, next: page.more, items: [...before.items, ...page.items] }),
      () => { put({ loading: false }); toast({ text: now.current.t("failed"), icon: NOTE_BAD }); },
    );
  }, [pane, pluginId]);

  const settle = useCallback((values: ActOptions["values"] | null) => {
    setConfirming((pending) => {
      if (pending && values !== null) setTimeout(() => run(pending.action, { ...pending.options, values: { ...pending.options.values, ...values } }), 0);
      return null;
    });
  }, [run]);
  const rated = useCallback((changed: boolean) => { setRating(null); if (changed) void refresh(true); }, [refresh]);

  const { latest, peek, alias, warm } = view;
  const scope = useMemo<ViewScope>(() => ({ pluginId, place, pane, act, aim, restate, latest, peek, alias, warm, more }), [pluginId, place, pane, act, aim, restate, latest, peek, alias, warm, more]);
  return { scope, confirming, settle, rating, rated, sheet, openSheet: setSheet };
}

/** Les clés de l'état d'avant, vidées : « Tout voir » ne garde pas les filtres d'un autre onglet. */
const emptied = (state: Record<string, unknown>): Record<string, string> => Object.fromEntries(Object.keys(state).map((key) => [key, ""]));
