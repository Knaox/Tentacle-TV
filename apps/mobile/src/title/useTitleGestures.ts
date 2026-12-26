/**
 * LES GESTES D'UN TITRE, les mêmes sur sa fiche et dans sa feuille : le moteur les rend en une réponse
 * (`library.titleSheet`), chaque geste se voit tout de suite et se défait s'il est refusé.
 */
import { useCallback, useMemo } from "react";
import { useTranslation } from "react-i18next";
import { useCoreGesture, useCoreQuery, type CoreCache } from "@tentacle-tv/api-client";
import type { TitleSheetView } from "@tentacle-tv/core/generated/TitleSheetView";
import type { UserDataToggle } from "@tentacle-tv/core/generated/UserDataToggle";
import { toast } from "@/kit/shell";

export const titleSheetIntent = (itemId: string) => ({ domain: "library", type: "titleSheet", itemId }) as const;

interface Flip {
  toggle: UserDataToggle;
  itemId: string;
  on: boolean;
}

/** Ce que la bascule change dans la vue montrée. « Vu » efface la reprise : le moteur la relit ensuite. */
export function flipped(view: TitleSheetView, { toggle, on }: Pick<Flip, "toggle" | "on">): TitleSheetView {
  if (toggle === "watchlist") return { ...view, watchlist: on };
  if (toggle === "favorite") return { ...view, favorite: on };
  const play = view.play && view.play.itemId === view.id ? { ...view.play, verb: "play" as const, at: null, resume: null } : view.play;
  return { ...view, watched: on, play };
}

export interface TitleGestures {
  view: TitleSheetView | undefined;
  /** Rien à montrer, et un refus. */
  failed: boolean;
  reload: () => Promise<unknown>;
  setList: (on: boolean) => void;
  setFavorite: (on: boolean) => void;
  setWatched: (on: boolean) => void;
  /** De 1 à 10 ; `null` retire la note. */
  rate: (score: number | null) => void;
}

export function useTitleGestures(itemId: string | null): TitleGestures {
  const { t } = useTranslation("titleMobile");
  const intent = useMemo(() => (itemId ? titleSheetIntent(itemId) : null), [itemId]);
  const { data: view, status, reload } = useCoreQuery(intent);
  const refused = useCallback(() => toast({ text: t("gestureFailed"), icon: "warning_circle-bold" }), [t]);

  const flip = useCoreGesture({
    ask: ({ toggle, itemId: target, on }: Flip) => ({ domain: "library", type: "setUserData", toggle, itemId: target, on }) as const,
    show: (change, cache) => { if (intent) cache.patch(intent, (shown) => flipped(shown, change)); },
    refused,
  });
  const rating = view?.rating ?? null;
  const showScore = (score: number | null, cache: CoreCache) => {
    if (intent) cache.patch(intent, (shown) => ({ ...shown, rating: shown.rating && { ...shown.rating, score } }));
  };
  const put = useCoreGesture({
    ask: (score: number) => ({ domain: "library", type: "rateItem", identity: rating!.identity, score, jellyfinItemId: itemId }) as const,
    show: showScore,
    refused,
  });
  const drop = useCoreGesture({
    ask: () => ({ domain: "library", type: "deleteRating", identity: rating!.identity }) as const,
    show: (_: null, cache) => showScore(null, cache),
    refused,
  });

  const run = flip.run;
  const listId = view?.listTargetId;
  const set = useCallback((toggle: UserDataToggle, target: string | null | undefined, on: boolean) => {
    if (target) void run({ toggle, itemId: target, on });
  }, [run]);
  const { run: putRun } = put;
  const { run: dropRun } = drop;
  const rateable = rating !== null;
  return {
    view,
    failed: status === "refused",
    reload,
    setList: useCallback((on: boolean) => set("watchlist", listId, on), [set, listId]),
    setFavorite: useCallback((on: boolean) => set("favorite", listId, on), [set, listId]),
    setWatched: useCallback((on: boolean) => set("played", itemId, on), [set, itemId]),
    rate: useCallback((score: number | null) => {
      if (!rateable) return;
      if (score === null) void dropRun(null); else void putRun(score);
    }, [rateable, dropRun, putRun]),
  };
}
