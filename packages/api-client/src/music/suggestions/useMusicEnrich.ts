/**
 * Octave — « Enrichir » une playlist (vague 4M, M-18) : l'état PAR PLAYLIST ET PAR COMPTE tenu par le serveur
 * (bureau, web et mobile voient le même), sa bascule, « Autres suggestions », et les deux gestes d'une suggestion
 * (« Ajouter à la playlist », « Ne plus proposer »). Chaque réponse EST le nouvel état (posé dans le cache) ; un
 * autre appareil du compte le fait relire par `music:enrich` (`useMusicLive`).
 *
 * La bascule ne s'affiche que si le serveur déclare `music.enrich` ET que l'état l'offre (`offered` : une extension
 * fournit des suggestions à ce compte) — jamais d'après le nom d'une extension.
 */

import { useCallback, useState } from "react";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import type { MusicEnrichState, MusicEnrichSuggestion } from "@tentacle-tv/shared/music";
import { useServerCapability } from "../../hooks/useServerCapabilities";
import { musicKeys } from "../musicQueryKeys";
import { musicSuggestionsApi } from "./musicSuggestionsApi";

/** Pendant un tirage (`preparing`), un repli : relire toutes ces ms si l'évènement `music:enrich` se perd. */
export const ENRICH_PREPARING_POLL_MS = 4_000;

/** v5 appelle `refetchInterval(query)`, v4 (la TV) `refetchInterval(data, query)` : les deux formes. */
export function enrichPollInterval(...args: unknown[]): number | false {
  const first = args[0] as { state?: { data?: MusicEnrichState } } | MusicEnrichState | undefined;
  const data = first && "state" in first && first.state ? first.state.data : (first as MusicEnrichState | undefined);
  return data?.preparing ? ENRICH_PREPARING_POLL_MS : false;
}

export interface MusicEnrich {
  /** L'état connu (`null` tant qu'il n'a pas répondu, ou sans la capacité). */
  state: MusicEnrichState | null;
  /** La bascule s'affiche. */
  offered: boolean;
  enabled: boolean;
  preparing: boolean;
  suggestions: readonly MusicEnrichSuggestion[];
  /** Un geste est en route (bascule, autres suggestions) : son bouton attend. */
  busy: boolean;
  /** Le dernier geste a échoué (le serveur ne répond pas) : l'état d'avant reste. */
  failed: boolean;
  setEnabled: (enabled: boolean) => Promise<boolean>;
  refresh: () => Promise<boolean>;
  /** Après « Ajouter à la playlist » : la suggestion quitte la liste. */
  dismiss: (suggestionId: string) => Promise<boolean>;
  block: (suggestionId: string) => Promise<boolean>;
}

export function useMusicEnrich(playlistId: string | null | undefined): MusicEnrich {
  const capable = useServerCapability("music.enrich");
  const qc = useQueryClient();
  const key = musicKeys.enrich(playlistId ?? "");
  const query = useQuery({
    queryKey: key,
    queryFn: ({ signal }) => musicSuggestionsApi.enrich(playlistId!, signal),
    enabled: capable && !!playlistId,
    staleTime: 60_000,
    refetchInterval: enrichPollInterval as never,
  });
  const [busy, setBusy] = useState(false);
  const [failed, setFailed] = useState(false);
  const run = useCallback(
    async (call: () => Promise<MusicEnrichState>, holds: boolean): Promise<boolean> => {
      if (!playlistId) return false;
      if (holds) setBusy(true);
      try {
        const next = await call();
        qc.setQueryData(musicKeys.enrich(playlistId), next);
        setFailed(false);
        return true;
      } catch {
        setFailed(true);
        return false;
      } finally {
        if (holds) setBusy(false);
      }
    },
    [playlistId, qc],
  );
  const state = capable ? (query.data ?? null) : null;
  const offered = state?.offered === true;
  return {
    state,
    offered,
    enabled: offered && state?.enabled === true,
    preparing: offered && state?.preparing === true,
    suggestions: offered && state?.enabled ? state.suggestions : [],
    busy,
    failed,
    setEnabled: (enabled) => run(() => musicSuggestionsApi.setEnrich(playlistId!, enabled), true),
    refresh: () => run(() => musicSuggestionsApi.refresh(playlistId!), true),
    dismiss: (id) => run(() => musicSuggestionsApi.dismiss(playlistId!, id), false),
    block: (id) => run(() => musicSuggestionsApi.block(playlistId!, id), false),
  };
}
