/** La file à venir, demandée au moteur pendant qu'on la regarde, et relue quand il dit qu'elle a changé. Fermée, rien. */
import { useEffect, useState } from "react";
import { askCore, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { CoreDoor } from "@tentacle-tv/core";
import type { OctaveQueueRows } from "@tentacle-tv/core/generated/octave/OctaveQueueRows";

const MOVES = new Set(["queueChanged", "playabilityLearned"]);

export function useQueueRows(): OctaveQueueRows | null {
  const [rows, setRows] = useState<OctaveQueueRows | null>(null);
  useEffect(() => {
    let watching = true;
    let leave = () => undefined as void;
    let asking = false;
    let late = false;
    // Plusieurs changements d'un coup (un titre qui s'enchaîne) n'en relisent qu'un.
    const read = async (door: CoreDoor) => {
      late = true;
      if (asking) return;
      asking = true;
      while (late && watching) {
        late = false;
        const answer = await askCore(door, { domain: "octave", type: "queueRows" });
        if (answer.ok && watching) setRows(answer.data);
      }
      asking = false;
    };
    void whenCoreDoorSettled().then((door) => {
      if (!door || !watching) return;
      leave = door.subscribe((event) => { if (event.domain === "octave" && MOVES.has(event.type)) void read(door); });
      void read(door);
    });
    return () => {
      watching = false;
      leave();
    };
  }, []);
  return rows;
}
