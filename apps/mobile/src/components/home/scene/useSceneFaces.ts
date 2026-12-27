import { useEffect, useMemo, useRef, useState } from "react";
import type { HomeSceneModel } from "@tentacle-tv/core/generated/HomeSceneModel";
import { INK, useLooks, type SkinFace } from "@/kit";

/** Au-delà, la scène paraît aux couleurs d'« Encre » : une image illisible ne la retient pas. */
const PATIENCE_MS = 700;

/** La scène et ses couleurs, ensemble : une peau par page, dans l'ordre. */
export interface DressedScene {
  model: HomeSceneModel;
  faces: SkinFace[];
}

/**
 * La scène ne paraît qu'avec ses couleurs, et n'en change qu'avec ses titres : une relecture qui apporte un film dont la
 * peau n'est pas encore connue laisse la scène d'avant à l'écran, le temps de l'apprendre. `null` : la toute première
 * n'est pas prête.
 */
export function useDressedScene(model: HomeSceneModel | null): DressedScene | null {
  const titles = useMemo(
    () => (model?.titles ?? []).map(({ id, smallUrl }) => ({ id, pictures: smallUrl ? [smallUrl] : [] })),
    [model],
  );
  const faces = useLooks(titles);
  const [late, setLate] = useState(false);
  const waiting = model !== null && faces === null;
  useEffect(() => {
    setLate(false);
    if (!waiting) return undefined;
    const timer = setTimeout(() => setLate(true), PATIENCE_MS);
    return () => clearTimeout(timer);
  }, [waiting, titles]);
  const ink = useMemo(() => titles.map(({ id }) => ({ ...INK, id: `ink:${id}` })), [titles]);
  const kept = useRef<DressedScene | null>(null);
  const worn = faces ?? (late ? ink : null);
  const dressed = useMemo(() => (model && worn ? { model, faces: worn } : null), [model, worn]);
  if (dressed) kept.current = dressed;
  return model ? (dressed ?? kept.current) : null;
}
