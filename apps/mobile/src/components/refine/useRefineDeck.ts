import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { askCore, readyCoreDoor, useCoreQuery, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { DiscoverySwipeAction } from "@tentacle-tv/core/generated/DiscoverySwipeAction";
import type { DiscoverySwipeCounts } from "@tentacle-tv/core/generated/DiscoverySwipeCounts";
import type { DiscoverySwipeDeck } from "@tentacle-tv/core/generated/DiscoverySwipeDeck";
import type { DiscoverySwipeVerdict } from "@tentacle-tv/core/generated/DiscoverySwipeVerdict";
import { toast } from "@/kit/shell";

export type Verdict = DiscoverySwipeVerdict;

/** Une carte telle que la pile la sert (`SwipeCard` du contrat, plus l'adresse de son affiche). */
export interface RefineCardData {
  key: string;
  mediaType: "movie" | "tv";
  tmdbId: number;
  title: string;
  year: number | null;
  genres: string[];
  voteAverage: number | null;
  posterUrl?: string | null;
  jellyfinItemId: string | null;
  reason: string | null;
}

/** Le verso : le titre dans la langue, le synopsis, la durée ou les saisons. */
export interface RefineDetails {
  title: string | null;
  overview: string | null;
  runtimeMinutes: number | null;
  seasons: number | null;
}

/** On recharge quand il en reste si peu : la pile ne s'arrête pas sous le doigt. */
const REFILL_AT = 6;
const EMPTY: DiscoverySwipeDeck = { queue: [], history: [], seen: [], counts: { like: 0, superlike: 0, dislike: 0, skip: 0 }, exhausted: false, loaded: false };

const target = (card: RefineCardData) => ({ mediaType: card.mediaType, tmdbId: card.tmdbId, ...(card.jellyfinItemId ? { itemId: card.jellyfinItemId } : {}) });

/**
 * LA SÉANCE d'« Affiner ». L'état (la file, l'historique, les compteurs) est réduit par le moteur, une action à la fois et
 * dans l'ordre ; les verdicts partent derrière, et un refus rend la carte. Aucune règle ici : on demande, on montre.
 */
export function useRefineDeck() {
  const { t, i18n } = useTranslation();
  const lang = i18n.language;
  const [deck, setDeck] = useState(EMPTY);
  const [failed, setFailed] = useState(false);
  const [libraryOnly, setLibraryOnly] = useState(false);
  const live = useRef({ deck: EMPTY, exclude: [] as string[], fetching: false, line: Promise.resolve() as Promise<unknown>, gone: false });
  useEffect(() => {
    const here = live.current;
    here.gone = false;
    return () => { here.gone = true; };
  }, []);

  const reduce = useCallback((action: DiscoverySwipeAction): Promise<void> => {
    const here = live.current;
    const step = async () => {
      const door = readyCoreDoor();
      if (!door || here.gone) return;
      const reply = await askCore(door, { domain: "discovery", type: "refineReduce", state: here.deck, actions: [action] });
      const last = reply.ok ? reply.data[reply.data.length - 1] : undefined;
      if (!last || here.gone) return;
      here.deck = last.state;
      here.exclude = last.exclude;
      setDeck(last.state);
    };
    here.line = here.line.then(step, step);
    return here.line as Promise<void>;
  }, []);

  const refill = useCallback(async () => {
    const here = live.current;
    if (here.fetching || here.gone || (here.deck.loaded && (here.deck.exhausted || here.deck.queue.length > REFILL_AT))) return;
    here.fetching = true;
    const door = await whenCoreDoorSettled();
    const reply = door ? await askCore(door, { domain: "discovery", type: "refineDeck", lang, exclude: here.exclude }) : null;
    here.fetching = false;
    if (here.gone) return;
    if (!reply?.ok) {
      setFailed(!here.deck.loaded);
      return;
    }
    const batch = reply.data as { cards?: unknown[]; counts?: DiscoverySwipeCounts; tmdbConfigured?: boolean };
    setFailed(false);
    setLibraryOnly(batch.tmdbConfigured === false);
    await reduce({ type: "loaded", cards: batch.cards ?? [], ...(batch.counts ? { counts: batch.counts } : {}) });
  }, [lang, reduce]);
  useEffect(() => { void refill(); }, [refill]);

  const judge = useCallback((card: RefineCardData, verdict: Verdict) => {
    void reduce({ type: "judged", verdict }).then(refill);
    const door = readyCoreDoor();
    if (!door) return;
    void askCore(door, { domain: "discovery", type: "refineJudge", verdict, ...target(card) }).then((reply) => {
      if (reply.ok || live.current.gone) return;
      toast({ text: t("swipe:saveFailed"), icon: "warning_circle-regular" });
      void reduce({ type: "restore", key: card.key });
    });
  }, [reduce, refill, t]);

  const undo = useCallback(() => {
    const last = live.current.deck.history[live.current.deck.history.length - 1];
    if (!last) return null;
    void reduce({ type: "undone" });
    const door = readyCoreDoor();
    if (door) void askCore(door, { domain: "discovery", type: "refineUndo", ...target(last.card as RefineCardData) });
    return last as { card: RefineCardData; verdict: Verdict };
  }, [reduce]);

  const queue = deck.queue as RefineCardData[];
  return useMemo(() => ({
    queue, counts: deck.counts, canUndo: deck.history.length > 0, loaded: deck.loaded, failed, libraryOnly, judge, undo, retry: refill,
  }), [queue, deck, failed, libraryOnly, judge, undo, refill]);
}

/** Le verso d'une carte ; `undefined` : pas encore là. */
export function useRefineDetails(card: RefineCardData | undefined): RefineDetails | undefined {
  const { i18n } = useTranslation();
  const answer = useCoreQuery(card ? { domain: "discovery", type: "refineDetails", lang: i18n.language, ...target(card) } : null);
  return answer.data as RefineDetails | undefined;
}
