/**
 * « Garder hors ligne » d'un titre du moteur : son état sur cet appareil, et ce que l'appui ouvre. La feuille
 * (`offline/keep`) lit elle-même le titre.
 */
import { useCallback } from "react";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useDeviceGroupState, useDeviceItemState } from "@/hooks/offline/useDeviceState";
import { useOfflineVisibility } from "@/hooks/offline/useOfflineVisibility";
import { useFicheFace } from "@/components/detail/ficheFace";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { openKeepOffline } from "@/offline/keep/keepOfflineStore";

export interface KeepOffline {
  /** `idle` : rien sur l'appareil ; `active` : en route ; `kept` : là (une série : quelques épisodes). */
  state: "idle" | "active" | "kept";
  label: string;
  open: () => void;
}

const SINGLE = new Set(["Movie", "Episode", "Video"]);

/** `null` : ce titre, ce compte ou cet appareil ne gardent rien. Rien ne se dessine alors. */
export function useKeepOffline(title: { id: string; kind: string } | null): KeepOffline | null {
  const { t } = useTranslation(["offline", "titleMobile"]);
  const router = useRouter();
  const { canKeep } = useOfflineVisibility();
  const offline = useOfflineMode();
  const series = title?.kind === "Series";
  const own = useDeviceItemState(series ? undefined : title?.id);
  const group = useDeviceGroupState(series ? title?.id : undefined);

  const active = series ? group.active > 0 : own === "active";
  const kept = series ? group.kept > 0 : own === "complete";
  const state = active ? "active" : kept ? "kept" : "idle";
  // Une série en partie gardée rouvre sa feuille : il reste des saisons.
  const asks = !offline && (state === "idle" || (series && !active));

  const id = title?.id;
  const skin = useFicheFace();
  const open = useCallback(() => {
    if (id === undefined) return;
    if (asks) openKeepOffline({ itemId: id, skin });
    else router.push("/on-device");
  }, [id, asks, skin, router]);

  if (!title || !(series || SINGLE.has(title.kind))) return null;
  // Garder se demande au serveur : hors ligne, le bouton ne dit plus que ce qui est déjà là.
  if ((!canKeep || offline) && state === "idle") return null;
  const label = active ? t("stateInProgress") : kept && !series ? t("stateOnDevice") : t("titleMobile:offline");
  return { state, label, open };
}
