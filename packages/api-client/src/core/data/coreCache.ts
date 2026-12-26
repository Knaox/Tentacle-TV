/**
 * CE QU'UN GESTE MONTRE avant que le moteur n'ait répondu, et comment l'annuler. Un écran change ce qui est
 * montré par `patch` ; si le geste est refusé, `undo` rend l'image d'avant et la relit.
 */
import type { AnswerOf, Intent } from "@tentacle-tv/core";
import type { InfiniteData, QueryClient, QueryKey } from "@tanstack/react-query";
import { coreKey, corePagesKey } from "./coreKey";

export interface CoreCache {
  /** Ce qui est connu de cette question ; `undefined` : rien. */
  read<I extends Intent>(intent: I): AnswerOf<I> | undefined;
  /** Change ce qui est montré de cette question (toutes ses pages, si elle se lit par pages). Rien de connu : rien. */
  patch<I extends Intent>(intent: I, change: (data: AnswerOf<I>) => AnswerOf<I>): void;
}

export interface UndoableCache extends CoreCache {
  undo(): void;
}

interface Patched {
  key: QueryKey;
  before: unknown;
  after: unknown;
}

export function undoableCache(client: QueryClient): UndoableCache {
  const patched: Patched[] = [];
  const put = (key: QueryKey, change: (known: unknown) => unknown): void => {
    const before = client.getQueryData(key);
    if (before === undefined) return;
    // Une relecture en vol montrerait l'état d'avant le geste.
    void client.cancelQueries({ queryKey: key, exact: true });
    const after = change(before);
    client.setQueryData(key, after);
    patched.push({ key, before, after: client.getQueryData(key) });
  };
  return {
    read: (intent) => client.getQueryData(coreKey(intent)),
    patch: (intent, change) => {
      const one = change as (data: unknown) => unknown;
      put(coreKey(intent), one);
      put(corePagesKey(intent), (known) => {
        const all = known as InfiniteData<unknown>;
        return { ...all, pages: all.pages.map(one) };
      });
    },
    undo: () => {
      for (const { key, before, after } of patched.reverse()) {
        // Un geste plus récent a changé la même réponse : son image reste, la relecture tranchera.
        if (client.getQueryData(key) === after) client.setQueryData(key, before);
        void client.invalidateQueries({ queryKey: key, exact: true });
      }
    },
  };
}
