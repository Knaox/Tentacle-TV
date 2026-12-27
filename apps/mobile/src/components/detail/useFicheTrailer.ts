import { useMemo } from "react";
import { Linking } from "react-native";
import { useRouter, type Href } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreFeature, useCoreQuery } from "@tentacle-tv/api-client";
import type { DiscoveryTrailerEntry } from "@tentacle-tv/core/generated/DiscoveryTrailerEntry";
import type { LibraryFicheView } from "@tentacle-tv/core/generated/LibraryFicheView";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { openPlayer } from "@/player/openPlayer";
import { MOBILE_PLAYABLE } from "@/trailers/trailerPlatform";
import { trailerRouteHref, type TrailerRouteItemType } from "@/trailers/trailerRoute";

export interface FicheTrailer {
  /** `null` : ce titre n'a pas de bande-annonce que ce téléphone sache lire. Pas de bouton. */
  open: (() => void) | null;
  /** Toutes celles du catalogue, pour la rangée « Extras ». */
  entries: readonly DiscoveryTrailerEntry[];
  openEntry: (entry: DiscoveryTrailerEntry) => void;
}

const DESCRIBED = new Set(["Movie", "Series", "Season", "Episode"]);
const NONE: readonly DiscoveryTrailerEntry[] = [];

/** Le nom d'une vidéo dans l'adresse de son écran : `yt:<id>`, `dm:<id>` ; un fichier du serveur n'y passe pas. */
export function startOf({ playback }: Pick<DiscoveryTrailerEntry, "playback">): string | undefined {
  if (playback.kind === "youtube") return `yt:${playback.ytId}`;
  if (playback.kind === "dailymotion") return `dm:${playback.videoId}`;
  return undefined;
}

/** La bande-annonce d'une fiche : celle du serveur dans le lecteur de l'app, celle du catalogue dans son écran, sans publicité. Hors ligne : aucune. */
export function useFicheTrailer(view: LibraryFicheView | undefined): FicheTrailer {
  const { i18n } = useTranslation();
  const router = useRouter();
  const known = useCoreFeature("library.detail");
  const id = view && DESCRIBED.has(view.kind) ? view.id : null;
  const offline = useOfflineMode();
  const { data: found } = useCoreQuery(id && known && !offline ? { domain: "discovery", type: "ficheTrailers", itemId: id, lang: i18n.language, playable: MOBILE_PLAYABLE } : null);
  // Une réponse d'avant la coupure ne se lirait plus.
  const data = offline ? undefined : found;
  const itemType = view?.kind as TrailerRouteItemType | undefined;
  return useMemo(() => {
    const openEntry = (entry: DiscoveryTrailerEntry) => {
      if (entry.playback.kind === "jellyfin") { openPlayer(entry.playback.itemId); return; }
      if (id && itemType) router.push(trailerRouteHref({ target: { kind: "item", itemId: id, itemType }, start: startOf(entry) }) as Href);
    };
    const target = data?.target;
    const open = !target ? null
      : target.kind === "local" ? () => openPlayer(target.itemId)
        : target.kind === "relay" ? () => openEntry(target.entry)
          : () => { void Linking.openURL(target.trailer.Url).catch(() => undefined); };
    return { open, entries: data?.entries ?? NONE, openEntry };
  }, [data, id, itemType, router]);
}
