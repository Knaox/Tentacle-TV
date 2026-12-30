import type { MediaItem } from "@tentacle-tv/shared";
import { oldestFirst } from "@tentacle-tv/tv-core";
import type { BenchData } from "./benchData";

/** Les titres d'une personne au banc : une vraie filmographie (`credits` de l'instantané), du plus ancien au plus récent. */
export function personItems(data: BenchData, personName: string): MediaItem[] {
  const id = data.snapshot.lists.people.find((pid) => data.item(pid)?.Name === personName);
  return oldestFirst(data.items(id ? data.snapshot.credits[id] : undefined));
}
