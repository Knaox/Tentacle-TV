/**
 * Dire ce que le moteur fait dire (`core/…/text/said.rs`) : un texte tel quel, ou une phrase de l'interface et ce qu'elle nomme.
 * Une valeur peut être elle-même une phrase : elle se traduit d'abord.
 */
import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { Said } from "@tentacle-tv/core/generated/Said";

type Translate = (key: string, values?: Record<string, unknown>) => string;

export function say(said: Said, t: Translate): string {
  if (typeof said === "string") return said;
  const values = Object.entries(said.values ?? {}).map(([name, value]) => [name, typeof value === "number" ? value : say(value, t)]);
  return t(said.key, Object.fromEntries(values));
}

/** Plusieurs, à la suite ; ce qui n'a rien à dire ne laisse pas de trou. */
export const sayAll = (all: readonly Said[], t: Translate, between = " "): string => all.map((one) => say(one, t)).filter(Boolean).join(between);

export interface Speaker {
  say: (said: Said) => string;
  sayAll: (all: readonly Said[], between?: string) => string;
}

export function useSay(): Speaker {
  const { t } = useTranslation();
  return useMemo(() => {
    const tr = t as unknown as Translate;
    return { say: (said) => say(said, tr), sayAll: (all, between) => sayAll(all, tr, between) };
  }, [t]);
}
