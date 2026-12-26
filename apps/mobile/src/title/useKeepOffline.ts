/**
 * « Garder hors ligne » d'un titre du moteur : son état sur cet appareil, et ce que l'appui ouvre. Le dialogue
 * (`offline/keep`) prend encore des titres entiers : ils se lisent au moment de l'appui, jamais avant.
 */
import { useCallback, useState } from "react";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { askCore, readyCoreDoor } from "@tentacle-tv/api-client";
import type { MediaItem } from "@tentacle-tv/shared";
import { useDeviceGroupState, useDeviceItemState } from "@/hooks/offline/useDeviceState";
import { useOfflineVisibility } from "@/hooks/offline/useOfflineVisibility";
import { toast } from "@/kit/shell";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { openKeepOffline } from "@/offline/keep/keepOfflineStore";

export interface KeepOffline {
  /** `idle` : rien sur l'appareil ; `active` : en route ; `kept` : là (une série : quelques épisodes). */
  state: "idle" | "active" | "kept";
  label: string;
  busy: boolean;
  open: () => void;
}

const SINGLE = new Set(["Movie", "Episode", "Video"]);

/** `null` : ce titre, ce compte ou cet appareil ne gardent rien. Rien ne se dessine alors. */
export function useKeepOffline(title: { id: string; kind: string; name: string } | null): KeepOffline | null {
  const { t } = useTranslation(["offline", "titleMobile"]);
  const router = useRouter();
  const { canKeep } = useOfflineVisibility();
  const offline = useOfflineMode();
  const series = title?.kind === "Series";
  const own = useDeviceItemState(series ? undefined : title?.id);
  const group = useDeviceGroupState(series ? title?.id : undefined);
  const [busy, setBusy] = useState(false);

  const active = series ? group.active > 0 : own === "active";
  const kept = series ? group.kept > 0 : own === "complete";
  const state = active ? "active" : kept ? "kept" : "idle";
  // Une série en partie gardée rouvre son dialogue : il reste des saisons.
  const asks = !offline && (state === "idle" || (series && !active));

  const open = useCallback(() => {
    if (!title) return;
    if (!asks) {
      router.push("/on-device");
      return;
    }
    const door = readyCoreDoor();
    if (!door) return;
    setBusy(true);
    const read = series
      ? askCore(door, { domain: "library", type: "seriesEpisodes", seriesId: title.id }).then((r) => (r.ok ? (r.data as unknown as MediaItem[]) : null))
      : askCore(door, { domain: "library", type: "item", itemId: title.id }).then((r) => (r.ok ? [r.data as unknown as MediaItem] : null));
    void read.then((items) => {
      setBusy(false);
      if (!items) toast({ text: t("titleMobile:loadFailed"), icon: "warning_circle-bold" });
      else openKeepOffline({ mode: series ? "series" : "single", items, title: title.name, ...(series ? { seriesId: title.id } : {}) });
    });
  }, [title, asks, series, router, t]);

  if (!title || !(series || SINGLE.has(title.kind))) return null;
  // Garder se demande au serveur : hors ligne, le bouton ne dit plus que ce qui est déjà là.
  if ((!canKeep || offline) && state === "idle") return null;
  const label = active ? t("stateInProgress") : kept && !series ? t("stateOnDevice") : t("titleMobile:offline");
  return { state, label, busy, open };
}
