import type { WatchTogetherIntent } from "@tentacle-tv/core/generated/WatchTogetherIntent";
import { followedSince } from "./roomEvents";
import { doInRoom } from "./roomDoor";
import { isWatching, openHall } from "./roomPaths";

/** Entrer dans un groupe (le créer, accepter, rejoindre ici) : sa salle s'ouvre, sauf si son film emmène déjà au lecteur. */
export async function enterRoom(intent: WatchTogetherIntent, refused?: string): Promise<boolean> {
  const since = Date.now();
  const entered = await doInRoom(intent, refused);
  if (entered && !followedSince(since) && !isWatching()) openHall();
  return entered;
}
