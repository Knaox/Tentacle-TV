import { useEffect, useState } from "react";
import { useCoreGesture, useCoreQuery } from "@tentacle-tv/api-client";

export interface EndRating {
  /** De 0 (pas noté) à 5. */
  stars: number;
  rate: (stars: number) => void;
}

/**
 * La note de ce qu'on vient de voir. Le moteur dit s'il se note (sur ce serveur, pour ce compte, avec ce que Jellyfin en
 * sait) et la note déjà posée ; `null` : pas d'étoiles. Une étoile vaut deux points sur dix.
 */
export function useEndRating(itemId: string | null): EndRating | null {
  const sheet = useCoreQuery(itemId ? { domain: "library", type: "titleSheet", itemId } : null, { select: (view) => view.rating });
  const [score, setScore] = useState<number | null>(null);
  const known = sheet.data?.score ?? null;
  useEffect(() => setScore(known), [known, itemId]);
  const identity = sheet.data?.identity ?? null;
  const pose = useCoreGesture({
    ask: (value: number) => ({ domain: "library", type: "rateItem", identity: identity!, score: value, jellyfinItemId: itemId }) as const,
    refused: () => setScore(known),
  });
  const clear = useCoreGesture({
    ask: (_value: null) => ({ domain: "library", type: "deleteRating", identity: identity! }) as const,
    refused: () => setScore(known),
  });
  if (!identity) return null;
  return {
    stars: score === null ? 0 : Math.ceil(score / 2),
    rate: (stars) => {
      setScore(stars === 0 ? null : stars * 2);
      void (stars === 0 ? clear.run(null) : pose.run(stars * 2));
    },
  };
}
