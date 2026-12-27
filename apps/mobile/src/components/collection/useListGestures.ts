/** Les gestes communs à Ma liste et Mes favoris : ouvrir ou choisir, retirer (et annuler), lancer la soirée. */
import { useCallback, useMemo, useState } from "react";
import { Alert } from "react-native";
import { useTranslation } from "react-i18next";
import { askOrRefuse } from "@tentacle-tv/api-client";
import type { TitleTile } from "@tentacle-tv/core/generated/TitleTile";
import { holdTile, useOpenTile } from "@/components/catalog/tile";
import { toast } from "@/kit/shell";
import { openPlayer } from "@/player/openPlayer";
import type { ListPage } from "./useListPage";
import { useSelection } from "./useSelection";
import { useCounts } from "@/hooks/useCounts";

const EVENING_IMAGES = { posterHeight: 450, bannerHeight: 600, logoHeight: 0, quality: 82 };

export function useListGestures(page: ListPage) {
  const { t } = useTranslation(["common", "watchlist", "mue"]);
  const { counted } = useCounts();
  const { list, tiles, stage, remove, restore } = page;
  const selection = useSelection();
  const { keys, toggle, stop } = selection;
  const openTile = useOpenTile();
  const open = useCallback((tile: TitleTile) => (keys ? toggle(tile.key) : openTile(tile)), [keys, toggle, openTile]);

  const [undone, setUndone] = useState<{ text: string; tiles: readonly TitleTile[] } | null>(null);
  const [busy, setBusy] = useState(false);
  const take = useCallback(async (some: readonly TitleTile[]) => {
    const text = some.length === 1 ? t(list === "watchlist" ? "watchlist:removed" : "common:removedFromFavorites", { title: some[0].title }) : t("common:removedMany", counted(some.length));
    setUndone({ text, tiles: some });
    if (!(await remove(some))) {
      setUndone(null);
      toast({ text: t("common:contentErrorTitle"), icon: "warning_circle-regular" });
    }
  }, [list, remove, t, counted]);
  const removeOne = useCallback((tile: TitleTile) => void take([tile]), [take]);
  const undo = useMemo(() => (undone ? {
    text: undone.text,
    run: () => { void restore(undone.tiles); setUndone(null); },
  } : null), [undone, restore]);
  const forgetUndo = useCallback(() => setUndone(null), []);

  /** Un lot se confirme : un seul appui en retirait des dizaines. */
  const removeChosen = useCallback(() => {
    const chosen = tiles.filter((tile) => keys?.has(tile.key));
    if (chosen.length === 0) return;
    Alert.alert(
      t(list === "watchlist" ? "common:removeFromWatchlistTitle" : "common:removeFromFavoritesTitle", counted(chosen.length)),
      t("common:removeFromCollectionBody"),
      [
        { text: t("common:cancel"), style: "cancel" },
        { text: t("common:removeCount", counted(chosen.length)), style: "destructive", onPress: () => {
          setBusy(true);
          void take(chosen).finally(() => { setBusy(false); stop(); });
        } },
      ],
    );
  }, [tiles, keys, list, take, stop, t, counted]);

  const [starting, setStarting] = useState(false);
  const evening = useCallback(() => {
    setStarting(true);
    askOrRefuse({
      domain: "library", type: "eveningStart", ids: tiles.map((tile) => tile.id), watchedOnly: stage === "watched", imageSizes: EVENING_IMAGES,
    }).then(([first]) => {
      if (first) openPlayer(first.itemId);
      else toast({ text: t("mue:library.nothingUnseen"), icon: "check_circle-regular" });
    }).catch(() => toast({ text: t("common:contentErrorTitle"), icon: "warning_circle-regular" })).finally(() => setStarting(false));
  }, [tiles, stage, t]);

  return { selection, open, hold: keys ? undefined : holdTile, removeOne, removeChosen, busy, undo, forgetUndo, evening, starting };
}
