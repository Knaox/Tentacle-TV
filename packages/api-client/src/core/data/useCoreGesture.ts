/**
 * ÉCRIRE par le moteur, et revenir en arrière s'il refuse.
 *
 *   const favorite = useCoreGesture({
 *     ask: (on: boolean) => ({ domain: "library", type: "setUserData", toggle: "favorite", itemId, on }),
 *     show: (on, cache) => cache.patch(fiche, (view) => ({ ...view, isFavorite: on })),
 *   });
 *   favorite.run(true);
 *
 * Ce que le geste rend faux n'est pas à dire : le moteur l'annonce, les écrans montrés se relisent (`coreData.ts`).
 * Quand sa réponse est déjà la lecture relue (`navBarPin` rend la barre), elle la remplace sans requête.
 */
import { useCallback, useEffect, useRef, useState } from "react";
import type { AnswerOf, CoreResult, Intent } from "@tentacle-tv/core";
import { useQueryClient, type QueryClient } from "@tanstack/react-query";
import { askOrRefuse, codeOf } from "./askOrRefuse";
import { undoableCache, type CoreCache } from "./coreCache";
import { attachCoreData } from "./coreData";
import { coreKey } from "./coreKey";

export interface CoreGestureOptions<V, I extends Intent> {
  /** L'intention à envoyer pour cette valeur. */
  ask: (value: V) => I;
  /** Ce qui se voit tout de suite ; défait si le moteur refuse. */
  show?: (value: V, cache: CoreCache) => void;
  done?: (data: AnswerOf<I>, value: V) => void;
  refused?: (code: string, value: V) => void;
}

export interface CoreGesture<V, I extends Intent> {
  /** Envoie le geste. Deux gestes de suite partent dans l'ordre, l'un après l'autre. Ne lève jamais. */
  run: (value: V) => Promise<CoreResult<AnswerOf<I>>>;
  pending: boolean;
  /** Le refus du dernier geste ; `null` : aucun, ou un nouveau est parti. */
  code: string | null;
}

/** La file des gestes d'une app : chacun attend le précédent de la même série. */
type Series = { last: Promise<unknown> };

/** Envoie un geste hors d'un composant. `series` : les gestes qui se suivent (un par bouton). */
export async function runCoreGesture<V, I extends Intent>(
  client: QueryClient,
  options: CoreGestureOptions<V, I>,
  value: V,
  series: Series = { last: Promise.resolve() },
): Promise<CoreResult<AnswerOf<I>>> {
  const data = attachCoreData(client);
  const cache = undoableCache(client);
  data.gestureStarted();
  options.show?.(value, cache);
  const before = series.last;
  const work = async (): Promise<CoreResult<AnswerOf<I>>> => {
    await before;
    const intent = options.ask(value);
    try {
      const answer = await askOrRefuse(intent);
      const reread = data.table().rereadBy(intent);
      // Un geste plus récent est déjà à l'image : sa réponse à lui la remplacera.
      if (reread && data.gesturesRunning() === 1) client.setQueryData(coreKey(reread), answer);
      return { ok: true, data: answer };
    } catch (error) {
      cache.undo();
      return { ok: false, code: codeOf(error) ?? "internal" };
    }
  };
  const running = work().finally(data.gestureEnded);
  series.last = running;
  const result = await running;
  if (result.ok) options.done?.(result.data, value);
  else options.refused?.(result.code, value);
  return result;
}

export function useCoreGesture<V, const I extends Intent>(options: CoreGestureOptions<V, I>): CoreGesture<V, I> {
  const client = useQueryClient();
  const latest = useRef(options);
  latest.current = options;
  const series = useRef<Series>({ last: Promise.resolve() });
  const [state, setState] = useState<{ running: number; code: string | null }>({ running: 0, code: null });
  const mounted = useRef(true);
  useEffect(() => {
    mounted.current = true;
    return () => {
      mounted.current = false;
    };
  }, []);

  const run = useCallback(
    async (value: V) => {
      setState(({ running }) => ({ running: running + 1, code: null }));
      const result = await runCoreGesture(client, latest.current, value, series.current);
      // L'écran a pu se fermer : le geste, lui, est allé au bout.
      if (mounted.current) setState(({ running }) => ({ running: running - 1, code: result.ok ? null : result.code }));
      return result;
    },
    [client],
  );
  return { run, pending: state.running > 0, code: state.code };
}
