/**
 * CE QUI AVANCE SEUL entre deux relectures : le moteur dit où en est chaque arrivée à cet instant (`viewProgress`), en une
 * question pour tout ce qui est à l'écran. Rien ne tourne si rien n'avance, et une affiche ne se redessine que quand son
 * pourcentage change.
 */
import { useEffect, useState } from "react";
import { askOrRefuse, useCoreScreenActive } from "@tentacle-tv/api-client";
import { useAppInFront } from "@/core/appInFront";
import type { ViewProgress } from "../types";

/** Un pour cent d'une arrivée de cinq minutes dure trois secondes. */
const EVERY = 2000;

interface Follower { progress: ViewProgress; tell: (value: number | null) => void }
const followers = new Set<Follower>();
let timer: ReturnType<typeof setInterval> | null = null;

async function ask(): Promise<void> {
  const asked = [...followers];
  if (asked.length === 0) return;
  const { values } = await askOrRefuse({ domain: "extensions", type: "viewProgress", items: asked.map(({ progress }) => progress), nowMs: Date.now() });
  asked.forEach((one, rank) => { if (followers.has(one)) one.tell(values[rank] ?? null); });
}
const tick = () => { void ask().catch(() => undefined); };

function follow(one: Follower): () => void {
  followers.add(one);
  timer ??= setInterval(tick, EVERY);
  // Un instant après, pour que toutes les affiches d'une page partent dans la même question.
  const first = setTimeout(tick, 0);
  return () => {
    clearTimeout(first);
    followers.delete(one);
    if (followers.size === 0 && timer) { clearInterval(timer); timer = null; }
  };
}

const percent = (value: number) => Math.floor(value * 100);

/** La part faite, de 0 à 1, à cet instant ; `null` : indéterminée. Elle ne change qu'au pour cent près. */
export function useLiveShare(progress: ViewProgress | null | undefined): number | null {
  const served = progress?.value ?? null;
  const [value, setValue] = useState(served);
  const front = useAppInFront();
  const active = useCoreScreenActive() && front;
  useEffect(() => { setValue(served); }, [served]);
  const moves = active && !!progress && served !== null && progress.etaSec !== null && progress.at !== null;
  useEffect(() => {
    if (!moves || !progress) return undefined;
    return follow({ progress, tell: (next) => setValue((was) => (next !== null && was !== null && percent(next) === percent(was) ? was : next)) });
  }, [moves, progress]);
  return value;
}
