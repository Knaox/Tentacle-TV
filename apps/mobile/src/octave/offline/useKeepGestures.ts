/**
 * Octave (mobile) — les gestes « Garder hors ligne » et « Retirer de cet appareil », et ce qu'ils disent (un message bref, jamais
 * une fenêtre) : combien de titres partent, ce qui ne peut pas être gardé, la place qui manque. Le moteur décide et fait
 * (`octave.kept`) ; le vocabulaire est celui du hors ligne (`musicOffline`).
 */
import { useCallback, useMemo } from "react";
import { useTranslation } from "react-i18next";
import type { KeepCollection } from "@tentacle-tv/core/generated/octave/KeepCollection";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { toast } from "@/kit/shell";
import { freeBytes } from "@/offline/engine/deviceFiles";
import { formatBytes } from "@/offline/formatBytes";
import { haptic } from "@/utils/haptics";
import { askKept } from "./askKept";

/** Ce qui n'a pas marché se lit : l'avis reste plus longtemps. */
const FAILED = { icon: "warning_circle-regular", duration: 4500 } as const;

/** Ce qui se retire : une collection (ce qu'elle seule retient), un titre, un transfert de la file. */
export type Dropped = { collection: string } | { track: string } | { fileId: number };

export interface KeepGestures {
  /** `missing` : seulement les titres de la collection qui ne sont pas là. Sans collection, un titre est gardé pour lui-même. */
  keep: (tracks: readonly MusicTrack[], collection?: KeepCollection | null, missing?: boolean) => Promise<void>;
  remove: (what: Dropped) => Promise<void>;
}

export function useKeepGestures(): KeepGestures {
  const { t } = useTranslation("musicOffline");

  const keep = useCallback(
    async (tracks: readonly MusicTrack[], collection: KeepCollection | null = null, missing = false) => {
      const outcome = await askKept<"keep">({
        what: "keep", tracks: tracks as unknown as Record<string, unknown>[], missing, freeBytes: freeBytes(), ...(collection ? { collection } : {}),
      }).catch(() => null);
      if (outcome?.kind === "noSpace") return void toast({ text: t("noSpace", { needed: formatBytes(outcome.neededBytes) }), ...FAILED });
      if (outcome?.kind !== "queued") return void toast({ text: t("failedAll"), ...FAILED });
      haptic("commit");
      const { count, refused } = outcome;
      toast({ text: [t("queued", { count }), refused > 0 ? t("refusedSome", { count: refused }) : null].filter(Boolean).join(". "), icon: "arrow_line_down-regular", duration: refused > 0 ? FAILED.duration : undefined });
    },
    [t],
  );

  const remove = useCallback(
    async (what: Dropped) => {
      const gone = await askKept<"drop">({ what: "drop", ...what }).then(() => true, () => false);
      if (gone) {
        haptic("destructive");
        toast({ text: t("removed") });
      } else toast({ text: t("failedAll"), ...FAILED });
    },
    [t],
  );

  return useMemo(() => ({ keep, remove }), [keep, remove]);
}
