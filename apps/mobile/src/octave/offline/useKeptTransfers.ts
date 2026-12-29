/**
 * Octave (mobile) — la file des transferts de la musique gardée, prête à dessiner : le lot, ce qui reste, le blocage, les rangées.
 * Le moteur la compte et la redit quand elle change (`octave.keptTransfers`), tant qu'un écran la montre. Aucun minuteur ici.
 */
import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useCoreEvent } from "@tentacle-tv/api-client";
import type { KeptTransferGesture } from "@tentacle-tv/core/generated/octave/KeptTransferGesture";
import type { KeptTransfers } from "@tentacle-tv/core/generated/octave/KeptTransfers";
import { haptic } from "@/utils/haptics";
import { askKept } from "./askKept";

export function useKeptTransfers(): KeptTransfers | null {
  const { i18n } = useTranslation();
  const lang = i18n.language;
  const [transfers, setTransfers] = useState<KeptTransfers | null>(null);
  useEffect(() => {
    let alive = true;
    void askKept<"watch">({ what: "watch", lang }).then((told) => alive && setTransfers(told), () => undefined);
    return () => {
      alive = false;
      void askKept<"unwatch">({ what: "unwatch" }).catch(() => undefined);
    };
  }, [lang]);
  useCoreEvent("octave", "keptTransfers", (event) => setTransfers(event.transfers));
  return transfers;
}

/** Mettre en pause, reprendre, réessayer : une rangée, ou toute la file (jamais les films, qu'elle ne montre pas). */
export function moveTransfers(gesture: KeptTransferGesture, fileId?: number): void {
  void askKept<"transfer">({ what: "transfer", gesture, ...(fileId === undefined ? {} : { fileId }) }).then((moved) => { if (moved > 0) haptic("commit"); }, () => undefined);
}
