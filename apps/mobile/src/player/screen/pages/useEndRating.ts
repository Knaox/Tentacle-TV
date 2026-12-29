import { useEffect, useState } from "react";
import { useCoreGesture, useCoreQuery } from "@tentacle-tv/api-client";

export interface EndRating {
  /** De 0 (pas noté) à 5. */
  stars: number;
  rate: (stars: number) => void;
}

/**
 * La note de ce qu'on vient de voir. Le moteur dit s'il se note (sur ce serveur, pour ce compte, avec ce que Jellyfin en
 * sait) et la note déjà posée, en étoiles ; `null` : pas d'étoiles.
 */
export function useEndRating(itemId: string | null): EndRating | null {
  const sheet = useCoreQuery(itemId ? { domain: "library", type: "titleSheet", itemId } : null, { select: (view) => view.rating });
  const known = sheet.data?.stars ?? 0;
  const [stars, setStars] = useState(known);
  useEffect(() => setStars(known), [known, itemId]);
  const identity = sheet.data?.identity ?? null;
  const pose = useCoreGesture({
    ask: (value: number) => ({ domain: "library", type: "rateStars", identity: identity!, stars: value, jellyfinItemId: itemId }) as const,
    refused: () => setStars(known),
  });
  if (!identity) return null;
  return { stars, rate: (next) => { setStars(next); void pose.run(next); } };
}
