/**
 * Octave (mobile) — les questions à la musique gardée du moteur (`octave.kept`, `core/…/octave/door/kept.rs`). Rien ne se demande
 * avant que la base des titres gardés soit ouverte : une page dirait qu'il n'y a rien.
 */
import { useEffect, useState } from "react";
import { askOrRefuse, useCoreQuery, whenCoreDoorSettled, type CoreQuery, type CoreQueryOptions } from "@tentacle-tv/api-client";
import type { KeptAsk } from "@tentacle-tv/core/generated/octave/KeptAsk";
import type { KeptTold } from "@tentacle-tv/core/generated/octave/KeptTold";
import { whenOfflineReady } from "@/offline/engineRuntime";

type What = KeptAsk["what"];
type AskOf<W extends What> = Extract<KeptAsk, { what: W }>;
type Answer<W extends What> = Extract<KeptTold, { what: W }>;
export type ToldOf<W extends What> = Answer<W> extends { told: infer T } ? T : null;

/** Une seule forme pour TypeScript : la réponse porte le nom de la question. */
type KeptIntent = { domain: "octave"; type: "kept" } & AskOf<"marks">;
const intentOf = (ask: KeptAsk): KeptIntent => ({ domain: "octave", type: "kept", ...ask }) as KeptIntent;
const toldOf = <W extends What>(answer: unknown): ToldOf<W> => ((answer as { told?: unknown }).told ?? null) as ToldOf<W>;

let opened = false;
export async function whenKeptOpen(): Promise<void> {
  await whenCoreDoorSettled();
  await whenOfflineReady();
  opened = true;
}

/** Un geste, ou une question d'un instant ; lève un `CoreRefusal`. */
export async function askKept<W extends What>(ask: AskOf<W>): Promise<ToldOf<W>> {
  await whenKeptOpen();
  return toldOf<W>(await askOrRefuse(intentOf(ask)));
}

/** La même, tenue par un écran : le moteur dit quand elle change. `null` : rien à demander. */
export function useKept<W extends What>(ask: AskOf<W> | null, options: Pick<CoreQueryOptions<unknown, unknown>, "enabled"> = {}): CoreQuery<ToldOf<W>> {
  const [open, setOpen] = useState(opened);
  useEffect(() => {
    if (!open) void whenKeptOpen().then(() => setOpen(true));
  }, [open]);
  return useCoreQuery(ask ? intentOf(ask) : null, { enabled: open && options.enabled !== false, select: toldOf<W> });
}
