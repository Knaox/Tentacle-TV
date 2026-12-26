/** « AU HASARD » : le moteur tire un titre pas encore vu dans ce que la page montre ; sa fiche s'ouvre. Le suivant se prépare. */
import { useCallback, useEffect, useRef, useState } from "react";
import { Image } from "expo-image";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { askOrRefuse, useCorePrefetch } from "@tentacle-tv/api-client";
import type { LibraryBrowseState } from "@tentacle-tv/core/generated/LibraryBrowseState";
import type { WallPick } from "@tentacle-tv/core/generated/WallPick";
import { toast } from "@/kit/shell";

const IMAGES = { posterHeight: 600, bannerHeight: 1080, logoHeight: 200, quality: 85 };

export function useRandom(libraryId: string, state: LibraryBrowseState | null): { draw: () => void; drawing: boolean } {
  const { t } = useTranslation(["mue", "common"]);
  const router = useRouter();
  const prefetch = useCorePrefetch();
  const [drawing, setDrawing] = useState(false);
  const deck = useRef<{ of: string; ids: string[]; shown: string | null; next: WallPick | null }>({ of: "", ids: [], shown: null, next: null });
  const of = JSON.stringify([libraryId, state]);
  useEffect(() => { deck.current = { of, ids: [], shown: null, next: null }; }, [of]);

  const ask = useCallback((ids: string[], shown: string | null) => (
    askOrRefuse({ domain: "library", type: "wallPick", libraryId, state: state!, deck: ids, shown, imageSizes: IMAGES })
  ), [libraryId, state]);

  const draw = useCallback(() => {
    if (!state || drawing) return;
    const here = deck.current;
    setDrawing(true);
    void (async () => {
      try {
        const pick = here.next ?? await ask(here.ids, here.shown);
        if (deck.current !== here) return;
        here.next = null;
        here.ids = pick.deck;
        const id = pick.card?.item.Id;
        if (!id) {
          toast({ text: t("mue:library.nothingUnseen"), icon: "check_circle-regular" });
          return;
        }
        here.shown = id;
        router.push(`/media/${id}`);
        // Celui d'après, prêt : sa fiche et son décor.
        const next = await ask(here.ids, id);
        const after = next.card?.item.Id;
        if (deck.current !== here || !after || after === id) return;
        here.next = next;
        prefetch({ domain: "library", type: "ficheView", itemId: after });
        if (next.card?.bannerUrl) void Image.prefetch(next.card.bannerUrl);
      } catch {
        toast({ text: t("common:contentErrorTitle"), icon: "warning_circle-regular" });
      } finally {
        setDrawing(false);
      }
    })();
  }, [state, drawing, ask, router, prefetch, t]);
  return { draw, drawing };
}
