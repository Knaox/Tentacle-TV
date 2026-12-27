import { useCallback, useMemo } from "react";
import { useRouter } from "expo-router";
import type { RecoRowItem } from "@tentacle-tv/api-client";
import { useTitleProvider } from "@/components/external/useExternalTitle";
import type { Seed } from "@/extensionViews/act/seeds";
import { openAbsentTitle } from "@/extensionViews/pages/openExtension";

type RecoNavigable = Pick<RecoRowItem, "jellyfinItemId" | "mediaType" | "tmdbId">;

/**
 * OÙ MÈNE UNE RECOMMANDATION : un titre de la bibliothèque ouvre sa fiche ; un titre absent, la page que lui donne l'extension
 * qui le connaît (contrat `titles` : elle dit elle-même où). Sans une telle extension, il n'y a nulle part où aller
 * (`canOpen` = false, la carte le dit). `seed` : ce que la carte montre déjà, pour que la fiche s'ouvre dessus.
 */
export function useRecoNavigation() {
  const router = useRouter();
  const { provider } = useTitleProvider();
  const elsewhere = provider !== null;
  const canOpen = useCallback((item: RecoNavigable) => !!item.jellyfinItemId || elsewhere, [elsewhere]);
  const open = useCallback((item: RecoNavigable, seed?: Seed) => {
    if (item.jellyfinItemId) router.push(`/media/${item.jellyfinItemId}`);
    else if (elsewhere) openAbsentTitle(router, `${item.mediaType}:${item.tmdbId}`, seed);
  }, [router, elsewhere]);
  // Un objet stable : l'accueil le passe à ses rangées mémoïsées.
  return useMemo(() => ({ open, canOpen }), [open, canOpen]);
}
