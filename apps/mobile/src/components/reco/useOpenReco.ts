import { useCallback, useMemo } from "react";
import type { DiscoveryRecoCard } from "@tentacle-tv/core/generated/DiscoveryRecoCard";
import { recoKeyParts } from "./recoPage";
import { useRecoNavigation } from "@/hooks/useRecoNavigation";

type Openable = Pick<DiscoveryRecoCard, "key" | "jellyfinItemId">;

/** Où mène une recommandation : sa fiche, sinon la page que lui ouvre une extension ; sans l'une ni l'autre, nulle part. */
export function useOpenReco() {
  const { open: go, canOpen: can } = useRecoNavigation();
  const open = useCallback((card: Openable) => go({ ...recoKeyParts(card.key), jellyfinItemId: card.jellyfinItemId }), [go]);
  const canOpen = useCallback((card: Openable) => can({ ...recoKeyParts(card.key), jellyfinItemId: card.jellyfinItemId }), [can]);
  return useMemo(() => ({ open, canOpen }), [open, canOpen]);
}
