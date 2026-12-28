/**
 * Octave (mobile) — les gestes « Garder hors ligne » et « Retirer de cet
 * appareil », et ce qu'ils disent (un message bref, jamais une fenêtre) :
 * combien de titres partent, ce qui ne peut pas être gardé, la place qui manque.
 * Le moteur décide et fait, comme au bureau (`octave.offlineKeep`) ; le
 * vocabulaire est celui du hors ligne (`musicOffline`).
 */

import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import type { KeepCollection } from "@tentacle-tv/core/generated/octave/KeepCollection";
import type { KeptMusicTrack } from "@tentacle-tv/offline-core";
import { isTrackUnavailable } from "@tentacle-tv/shared/octave";
import type { MusicTrack } from "@tentacle-tv/shared/music";
import { toast } from "@/kit/shell";
import { formatBytes } from "@/offline/formatBytes";
import { haptic } from "@/utils/haptics";
import { keepMusic, removeKeptMusic } from "./engineMusic";
import { keptMusicStore } from "./keptMusic";
import { useOfflineSurface } from "./musicOfflineContext";

/** Ce qui n'a pas marché se lit : l'avis reste plus longtemps. */
const FAILED = { icon: "warning_circle-regular", duration: 4500 } as const;

export interface KeepGestures {
  keep: (tracks: readonly MusicTrack[], collection?: KeepCollection | null) => Promise<void>;
  remove: (kept: readonly KeptMusicTrack[], collectionKey?: string | null) => Promise<void>;
}

export function useKeepGestures(): KeepGestures {
  const { t } = useTranslation("musicOffline");
  const surface = useOfflineSurface();

  const keep = useCallback(
    async (tracks: readonly MusicTrack[], collection: KeepCollection | null = null) => {
      // Un titre qu'on sait indisponible n'est jamais tenté : ce n'est pas un refus à dire.
      const silent = tracks.filter(isTrackUnavailable).map((track) => track.key);
      const outcome = await keepMusic(tracks, collection, surface, silent).catch(() => null);
      await keptMusicStore.refresh();
      if (outcome?.kind === "noSpace") return void toast({ text: t("noSpace", { needed: formatBytes(outcome.neededBytes) }), ...FAILED });
      if (outcome?.kind !== "queued") return void toast({ text: t("failedAll"), ...FAILED });
      haptic("commit");
      const { count, refused } = outcome;
      toast({ text: [t("queued", { count }), refused > 0 ? t("refusedSome", { count: refused }) : null].filter(Boolean).join(". "), icon: "arrow_line_down-regular", duration: refused > 0 ? FAILED.duration : undefined });
    },
    [surface, t],
  );

  const remove = useCallback(
    async (kept: readonly KeptMusicTrack[], collectionKey: string | null = null) => {
      const gone = await removeKeptMusic(kept.map(({ fileId }) => fileId), collectionKey).then(() => true, () => false);
      await keptMusicStore.refresh();
      if (gone) {
        haptic("destructive");
        toast({ text: t("removed") });
      } else toast({ text: t("failedAll"), ...FAILED });
    },
    [t],
  );

  return { keep, remove };
}
