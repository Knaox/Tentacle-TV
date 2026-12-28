/**
 * LES GESTES D'UN TITRE, les mêmes sur sa fiche et dans sa feuille : le moteur les rend en une réponse
 * (`library.titleSheet`), chaque geste se voit tout de suite et se défait s'il est refusé.
 *
 * TANT QU'ON NE SAIT PAS, ON NE DIT PAS NON. Cette réponse est la plus lente (les notes, les droits, l'épisode à suivre) : ce
 * que la fiche sait déjà la précède, et rien d'autre ne se devine. Un appui parti avant elle se voit, attend, puis ne
 * s'écrit que s'il change quelque chose : « j'aime » sur un titre déjà aimé n'y touche pas.
 */
import { useCallback, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { useCoreGesture, useCorePrefetch, useCoreQuery, type CoreCache } from "@tentacle-tv/api-client";
import type { TitleSheetView } from "@tentacle-tv/core/generated/TitleSheetView";
import type { LibraryFicheView } from "@tentacle-tv/core/generated/LibraryFicheView";
import type { UserDataToggle } from "@tentacle-tv/core/generated/UserDataToggle";
import { toast } from "@/kit/shell";
import { changes, statesOf, statesOfFiche, type TitleStates } from "./titleStates";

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
  states: TitleStates;
  /** Rien à montrer, et un refus. */
  failed: boolean;
  reload: () => Promise<unknown>;
  setList: (on: boolean) => void;
  setFavorite: (on: boolean) => void;
  setWatched: (on: boolean) => void;
  /** De 1 à 10 ; `null` retire la note. */
  rate: (score: number | null) => void;
}

/** `fiche` : ce que la page montre déjà de ce titre, quand elle le sait avant ses gestes. */
export function useTitleGestures(itemId: string | null, fiche?: Pick<LibraryFicheView, "kind" | "userData">): TitleGestures {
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
  const prefetch = useCorePrefetch();
  // Ce qu'on a voulu avant la réponse : montré tout de suite, écrit quand elle est là.
  const [said, setSaid] = useState<TitleStates>({});
  const turns = useRef<Partial<Record<UserDataToggle, number>>>({});
  const set = useCallback(async (toggle: UserDataToggle, on: boolean) => {
    if (!intent) return;
    const target = (known: TitleSheetView) => (toggle === "played" ? known.id : known.listTargetId);
    if (view) { void run({ toggle, itemId: target(view), on }); return; }
    const turn = (turns.current[toggle] ?? 0) + 1;
    turns.current[toggle] = turn;
    setSaid((now) => ({ ...now, [toggle]: on }));
    // La réponse déjà en vol, pas une autre ; elle arrive même si l'écran s'est refermé entre-temps.
    const known = await prefetch(intent);
    // Le même bouton touché deux fois en l'attendant : seul le dernier appui compte.
    if (turns.current[toggle] !== turn) return;
    if (!known) refused();
    else if (changes(known, toggle, on)) void run({ toggle, itemId: target(known), on });
    setSaid(({ [toggle]: _done, ...rest }) => rest);
  }, [intent, view, prefetch, run, refused]);
  const shown = view ? statesOf(view) : fiche ? statesOfFiche(fiche) : null;
  const states = useMemo<TitleStates>(() => ({ ...shown, ...said }), [shown?.watchlist, shown?.favorite, shown?.played, said]); // eslint-disable-line react-hooks/exhaustive-deps
  const { run: putRun } = put;
  const { run: dropRun } = drop;
  const rateable = rating !== null;
  return {
    view,
    states,
    failed: status === "refused",
    reload,
    setList: useCallback((on: boolean) => void set("watchlist", on), [set]),
    setFavorite: useCallback((on: boolean) => void set("favorite", on), [set]),
    setWatched: useCallback((on: boolean) => void set("played", on), [set]),
    rate: useCallback((score: number | null) => {
      if (!rateable) return;
      if (score === null) void dropRun(null); else void putRun(score);
    }, [rateable, dropRun, putRun]),
  };
}
