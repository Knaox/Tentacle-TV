/**
 * Octave mobile — la musique EN DIRECT, une fois par coquille. Le moteur tient le canal du serveur, dit ce qui a changé, et chaque
 * page se relit d'elle-même (`useCoreQuery`). Ici, une seule chose : un cœur changé ailleurs (`octave.favoritesChanged`) se pose
 * partout où il se voit, sans rien relire. Ne rend rien.
 */
import { useQueryClient } from "@tanstack/react-query";
import { useCoreEvent } from "@tentacle-tv/api-client";
import { clearHeart } from "../gestures/hearts";
import { withHearts } from "./shownHearts";

const ofOctave = ({ queryKey }: { queryKey: readonly unknown[] }): boolean => queryKey[0] === "core" && (queryKey[1] as { domain?: string } | null)?.domain === "octave";

export function OctaveEventsHost() {
  const client = useQueryClient();
  useCoreEvent("octave", "favoritesChanged", ({ changes }) => {
    const hearts = new Map(changes.map(({ jellyfinId, favorite }) => [jellyfinId, favorite]));
    client.setQueriesData({ predicate: ofOctave }, (shown: unknown) => withHearts(shown, hearts));
    for (const { jellyfinId } of changes) clearHeart(`jf:${jellyfinId}`);
  });
  return null;
}
