/**
 * La file montrée : la dernière lue, sauf pendant qu'une main la tient (`grip.ts`). Quand elle avance au-dessus de ce qu'on
 * regarde, `lead` compte les rangs partis : la liste les garde en marge, et la ligne qu'on vise ne se dérobe pas.
 */
import { useCallback, useEffect, useLayoutEffect, useMemo, useRef, useState } from "react";
import type { OctaveQueueRows } from "@tentacle-tv/core/generated/octave/OctaveQueueRows";
import { leadOf } from "../../reorder/leadRule";
import { createGrip, type Grip } from "./grip";
import { queueLines, type QueueLines } from "./queueRows";

const later = (run: () => void, ms: number) => {
  const timer = setTimeout(run, ms);
  return () => clearTimeout(timer);
};

const keysOf = (file: QueueLines): string[] => file.lines.map((line) => line.key);

interface Held {
  file: QueueLines;
  lead: number;
  grip: Grip;
  /** La dernière file lue, montrée ou non. */
  today: () => QueueLines;
}

/** `topRow` : le rang de la première ligne visible, à virgule ; lu seulement quand la file change. */
export function useHeldFile(rows: OctaveQueueRows | null, topRow: () => number): Held {
  const latest = useMemo(() => queueLines(rows), [rows]);
  const [shown, setShown] = useState({ file: latest, lead: 0 });
  const refs = useRef({ latest, shown, topRow });
  refs.current = { latest, shown, topRow };

  const grip = useMemo(() => createGrip(() => {
    const { latest: file, shown: before, topRow: top } = refs.current;
    if (file === before.file) return;
    const lead = before.lead + (before.file.lines.length > 0 ? leadOf(keysOf(before.file), keysOf(file), top()) : 0);
    refs.current.shown = { file, lead };
    setShown(refs.current.shown);
  }, later), []);
  useLayoutEffect(() => { if (latest !== refs.current.shown.file) grip.arrive(); }, [grip, latest]);
  useEffect(() => () => grip.stop(), [grip]);

  const today = useCallback(() => refs.current.latest, []);
  return { ...shown, grip, today };
}
