import { useCallback, useRef } from "react";
import { useNavigation } from "@react-navigation/native";
import type { NativeStackNavigationProp } from "@react-navigation/native-stack";
import { useQueryClient } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import { fetchSeriesWatchState, useJellyfinClient, useUserId } from "@tentacle-tv/api-client";
import { seriesPlayTarget, type MediaItem } from "@tentacle-tv/shared";
import { eveningOf, type EveningTitle } from "@tentacle-tv/tv-core";
import { startEvening } from "../../lib/evening";
import type { RootStackParamList } from "../../navigation/types";
import { showNotice } from "../overlays/transientNotice";

const watched = (item: MediaItem): boolean => item.UserData?.Played === true;

/** Les titres d'une soirée : ce qui n'est pas vu, dans l'ordre montré (tv-core `library/evening`). */
export const eveningItems = (items: readonly MediaItem[]): MediaItem[] => eveningOf(items.map((item) => ({ item, watched: watched(item) }))).map(({ item }) => item);

/**
 * « LANCER LA SOIRÉE » (Ma liste) : ses titres pas encore vus se lisent à la
 * suite. Une série y met l'épisode qu'elle attend ; vue en entier, elle n'en est
 * pas. Le premier titre s'ouvre, le lecteur suit la suite (`lib/evening`,
 * `hooks/useNextTitle`). Rien à lire : un avis le dit.
 */
export function useEveningStart(items: readonly MediaItem[]): () => void {
  const client = useJellyfinClient();
  const userId = useUserId();
  const queryClient = useQueryClient();
  const navigation = useNavigation<NativeStackNavigationProp<RootStackParamList>>();
  const { t } = useTranslation();
  const busy = useRef(false);
  return useCallback(() => {
    if (busy.current || !userId) return;
    busy.current = true;
    const played = async (item: MediaItem): Promise<EveningTitle | null> => {
      if (item.Type !== "Series") return { itemId: item.Id, name: item.Name };
      const state = await queryClient
        .fetchQuery({ queryKey: ["series-watch-state", item.Id], staleTime: 60_000, queryFn: () => fetchSeriesWatchState(client, userId, item.Id) })
        .catch(() => null);
      const target = seriesPlayTarget(state);
      return target.kind === "episode" ? { itemId: target.episodeId, name: item.Name, series: item.Name } : null;
    };
    void Promise.all(eveningItems(items).map(played))
      .then((found) => {
        const titles = found.filter((title): title is EveningTitle => title !== null);
        if (titles.length === 0) return showNotice({ kind: "info", title: t("mue:library.nothingUnseen") });
        startEvening(userId, titles);
        return navigation.navigate("Player", { itemId: titles[0].itemId });
      })
      .finally(() => { busy.current = false; });
  }, [client, userId, queryClient, navigation, items, t]);
}
