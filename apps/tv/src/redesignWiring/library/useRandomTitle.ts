import { useCallback, useRef } from "react";
import { useTranslation } from "react-i18next";
import { fetchRandomTitles, useJellyfinClient, useTentacleConfig, useUserId } from "@tentacle-tv/api-client";
import { deckOf, drawFrom, drawingStatus } from "@tentacle-tv/tv-core";
import type { MediaItem } from "@tentacle-tv/shared";
import { catalogParams, hasPlatformFilter, type LibraryFilterState } from "../../hooks/libraryCatalogParams";
import { filterByPlatforms } from "../../hooks/usePlatformFilter";
import { useOpenDetail } from "../detail/useOpenDetail";
import { showNotice } from "../overlays/transientNotice";

/** Un tirage : de quoi en proposer d'autres sans rien relire ; plus large quand une plateforme se filtre ici. */
const DRAWN = 30;
const DRAWN_BY_PLATFORM = 300;

/**
 * « AU HASARD » (artefact « Mue TV ») : ouvre la fiche d'un titre pas encore vu,
 * tiré dans ce que la page montre — ses filtres tiennent (règle : tv-core
 * `library/randomPick`). Rien à proposer, ou une panne : un avis le dit.
 */
export function useRandomTitle(libraryId: string, filters: LibraryFilterState): () => void {
  const client = useJellyfinClient();
  const userId = useUserId();
  const { storage } = useTentacleConfig();
  const { openTitle } = useOpenDetail();
  const { t } = useTranslation();
  const drawn = useRef<{ filters: LibraryFilterState | null; deck: string[]; shown: string | null; busy: boolean }>({ filters: null, deck: [], shown: null, busy: false });
  return useCallback(() => {
    const state = drawn.current;
    if (state.busy || !userId) return;
    if (state.filters !== filters) Object.assign(state, { filters, deck: [] });
    const open = (deck: readonly string[]) => {
      const next = drawFrom(deck);
      state.deck = next.deck;
      if (!next.id) return showNotice({ kind: "info", title: t("mue:library.nothingUnseen") });
      state.shown = next.id;
      return openTitle({ Id: next.id });
    };
    if (state.deck.length > 0) return void open(state.deck);
    state.busy = true;
    const wanted = catalogParams({ ...filters, statusFilter: drawingStatus(filters.statusFilter) });
    const [url, token] = [storage.getItem("tentacle_server_url"), storage.getItem("tentacle_token")];
    fetchRandomTitles(client, userId, libraryId, wanted, hasPlatformFilter(filters) ? DRAWN_BY_PLATFORM : DRAWN)
      .then((items: MediaItem[]) => filterByPlatforms(items, filters.platformIds, url && token ? { url, token } : null))
      .then((items) => open(deckOf(items.map((item) => item.Id), state.shown)))
      .catch(() => showNotice({ kind: "error", title: t("common:contentErrorTitle") }))
      .finally(() => { state.busy = false; });
  }, [client, userId, storage, libraryId, filters, openTitle, t]);
}
