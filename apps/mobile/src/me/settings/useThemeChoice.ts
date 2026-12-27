/** Le thème du profil, et ce que les films en font. Un curseur se voit pendant le geste ; il se garde quand le doigt se lève. */
import { useCallback, useEffect, useRef } from "react";
import { askCore, useCoreGesture, useCoreQuery, whenCoreDoorSettled } from "@tentacle-tv/api-client";
import type { AppearanceFilmMode } from "@tentacle-tv/core/generated/AppearanceFilmMode";
import type { AppearanceLookAsk } from "@tentacle-tv/core/generated/AppearanceLookAsk";
import type { AppearanceSkin } from "@tentacle-tv/core/generated/AppearanceSkin";
import { faceOfLook, forgetLooks, useSkin } from "@/kit";
import { useRefused } from "../parts/useRefused";

const CHOICE = { domain: "appearance", type: "choice" } as const;

export const sameSkin = (one: AppearanceSkin, other: AppearanceSkin) => (
  one.hue === other.hue && one.chroma === other.chroma && one.keyHue === other.keyHue && one.keyChroma === other.keyChroma && one.keyLight === other.keyLight
);

export function useThemeChoice() {
  const { data } = useCoreQuery(CHOICE);
  const { wear } = useSkin();
  const asked = useRef(0);

  /** Vêt la page de ces couleurs sans rien garder ; la dernière demandée l'emporte. */
  const preview = useCallback(async (ask: AppearanceLookAsk) => {
    const mine = ++asked.current;
    const door = await whenCoreDoorSettled();
    if (!door || mine !== asked.current) return;
    const reply = await askCore(door, { domain: "appearance", type: "looks", asks: [ask] });
    if (reply.ok && mine === asked.current && reply.data[0]) wear(faceOfLook(`essai:${JSON.stringify(ask)}`, reply.data[0]));
  }, [wear]);
  useEffect(() => () => { asked.current += 1; }, []);

  const { run } = useCoreGesture({
    ask: (next: { theme?: AppearanceSkin; filmMode?: AppearanceFilmMode }) => ({ domain: "appearance", type: "choose", ...next }),
    show: (next, cache) => cache.patch(CHOICE, (view) => ({ ...view, ...(next.filmMode ? { filmMode: next.filmMode } : {}) })),
    // Toute l'app se revêt : les écrans déjà ouverts aussi.
    done: (view, _next) => { forgetLooks(); void view; },
    refused: useRefused(),
  });
  const keep = useCallback(async (theme: AppearanceSkin) => { await run({ theme }); }, [run]);
  const setFilmMode = useCallback((filmMode: AppearanceFilmMode) => void run({ filmMode }), [run]);
  return { choice: data, preview, keep, setFilmMode };
}
