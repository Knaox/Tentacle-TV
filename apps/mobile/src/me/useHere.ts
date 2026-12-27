/** Qui est ouvert et ce qui se règle ici, tel que le moteur le dit. La même lecture pour « Moi » et pour chacune de ses pages. */
import { useMemo } from "react";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { HandheldFacts } from "@tentacle-tv/core/generated/HandheldFacts";
import type { HandheldHere } from "@tentacle-tv/core/generated/HandheldHere";
import { liveTransfersSupported } from "@/offline/live/liveSurface";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { playerOptionsHere } from "./playerOptions";
import { useAppSession } from "@/session/useAppSession";
import { isLiquidGlassAvailable } from "@/theme/liquidGlass";
import { playerHere } from "./playerHere";

/** Ce que seul l'appareil sait. La plateforme ne change pas pendant la vie de l'app ; le réseau, si. */
export function useFacts(): HandheldFacts {
  const offline = useOfflineMode();
  return useMemo(() => {
    const player = playerHere();
    return {
      offline, liquidGlass: isLiquidGlassAvailable(), advancedPlayer: player.advancedEngine,
      playerOptions: playerOptionsHere(player).length > 0, bootIntro: true, liveTransfers: liveTransfersSupported(),
    };
  }, [offline]);
}

export interface Here {
  /** `undefined` : pas encore su. */
  here: HandheldHere | undefined;
  has: (entry: string) => boolean;
}

export function useHere(): Here {
  const { mode } = useAppSession();
  const facts = useFacts();
  const { data } = useCoreQuery(mode === null ? null : { domain: "accounts", type: "handheldHere", facts } as const);
  return useMemo(() => ({ here: data, has: (entry: string) => data !== undefined && entry in data.entries }), [data]);
}
