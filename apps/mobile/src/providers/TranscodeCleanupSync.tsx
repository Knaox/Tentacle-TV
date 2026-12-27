import { useEffect } from "react";
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";

/**
 * Au lancement : la conversion laissée par une app tuée en pleine lecture se libère. Le moteur en garde la trace et sait à qui
 * elle appartient (`core/…/playback/session/leftover.rs`) ; ici, seulement le moment.
 */
export function TranscodeCleanupSync() {
  useEffect(() => {
    void whenCoreDoorSettled().then((door) => { if (door) void askCore(door, { domain: "playback", type: "freeLeftover" }); });
  }, []);
  return null;
}
