import { useCallback, useEffect, useMemo, useRef } from "react";
import { useQueryClient } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { useJellyfinClient, useUserId } from "@tentacle-tv/api-client";
import type { MediaItem } from "@tentacle-tv/shared";
import { useGridColumns } from "../../redesign/screens/library/PosterGrid";
import { createWallTold, type WallToldSource } from "../../redesign/screens/library/wallTold";
import type { WallCard } from "../../redesign/screens/library/WallLine";
import { detailsOf, toldOf, type WallDetails } from "./wallDetails";

/** Gardés dix minutes : revenir sur un titre ne relit rien. */
const STALE_MS = 10 * 60_000;

/**
 * Ce que la tête d'un mur dit du titre visé (`WallTell`), hors du rendu de la
 * page. Le titre, l'année, la durée, les genres et la note viennent de la liste :
 * ils s'écrivent au pas même du focus. Le résumé et les étiquettes (« 4K »,
 * « VF · VOSTFR ») se lisent d'avance, UNE requête pour la ligne visée et la
 * suivante, quand le mur se pose : on ne les attend qu'après un long défilement.
 */
export function useWallTold(items: readonly MediaItem[]): {
  source: WallToldSource;
  onFocusCard: (card: WallCard, index: number) => void;
  /** Le mur s'est posé sur cette affiche : sa ligne et la suivante se préparent. */
  onSettled: (index: number) => void;
} {
  const client = useJellyfinClient();
  const userId = useUserId();
  const queryClient = useQueryClient();
  const { t, i18n } = useTranslation();
  const language = i18n.language;
  const columns = useGridColumns();
  const store = useMemo(createWallTold, []);
  const known = useRef(new Map<string, WallDetails>());
  const latest = useRef({ items, columns });
  latest.current = { items, columns };

  const tell = useCallback((index: number) => {
    const item = latest.current.items[index];
    store.set(item ? toldOf(item, known.current.get(item.Id), t, language) : null, index);
  }, [store, t, language]);

  const prepare = useCallback((index: number) => {
    const { items: all, columns: perLine } = latest.current;
    const start = Math.floor(index / perLine) * perLine;
    const ids = all.slice(start, start + 2 * perLine).map((item) => item.Id).filter((id) => !known.current.has(id));
    if (!userId || ids.length === 0) return;
    void queryClient
      .fetchQuery({
        queryKey: ["wall-details", ids.join(",")],
        staleTime: STALE_MS,
        queryFn: () => client.fetch<{ Items?: MediaItem[] }>(`/Users/${userId}/Items?Ids=${ids.join(",")}&Fields=Overview,MediaStreams&EnableImages=false&EnableUserData=false&EnableTotalRecordCount=false`),
      })
      .then((answer) => {
        for (const item of answer.Items ?? []) known.current.set(item.Id, detailsOf(item, language));
        // Le titre visé vient d'apprendre son résumé.
        const { index: now } = store.get();
        if (ids.includes(latest.current.items[now]?.Id ?? "")) tell(now);
      })
      // Sans réseau, la tête garde ce qu'elle a : rien à dire de plus.
      .catch(() => undefined);
  }, [client, userId, queryClient, language, store, tell]);

  // Le mur arrive, ou change de titres : la tête dit le premier, sans attendre un focus.
  const first = items[0]?.Id;
  useEffect(() => {
    if (!first) return;
    const { told, index } = store.get();
    const kept = told && latest.current.items[index]?.Id === told.id ? index : 0;
    tell(kept);
    prepare(kept);
  }, [items, first, store, tell, prepare]);

  const onFocusCard = useCallback((_card: WallCard, index: number) => tell(index), [tell]);
  return { source: store, onFocusCard, onSettled: prepare };
}
