import { useMemo } from "react";
import { Linking } from "react-native";
import { useRouter, type Href } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreFeature, useCoreQuery } from "@tentacle-tv/api-client";
import type { DiscoveryTrailerEntry } from "@tentacle-tv/core/generated/DiscoveryTrailerEntry";
import type { OnlineExtra } from "@tentacle-tv/core/generated/OnlineExtra";
import type { LibraryFicheView } from "@tentacle-tv/core/generated/LibraryFicheView";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { openPlayer } from "@/player/openPlayer";
import { MOBILE_PLAYABLE } from "@/trailers/trailerPlatform";
import { trailerRouteHref, type TrailerRouteItemType } from "@/trailers/trailerRoute";

export interface FicheTrailer {
  /** `null` : ce titre n'a pas de bande-annonce que ce téléphone sache lire. Pas de bouton. */
  open: (() => void) | null;
  /** Les vidéos en ligne, pour la rangée « Extras ». */
  extras: readonly OnlineExtra[];
  /** Celle-là, dans l'écran des bandes-annonces ; la file continue après elle. */
  openOnline: (key: string) => void;
}

const DESCRIBED = new Set(["Movie", "Series", "Season", "Episode"]);
const NONE: readonly OnlineExtra[] = [];

/** Son nom dans l'adresse de son écran, comme celui des « Extras ». */
const nameOf = ({ playback }: DiscoveryTrailerEntry): string => (playback.kind === "youtube" ? `yt:${playback.ytId}` : playback.kind === "dailymotion" ? `dm:${playback.videoId}` : "");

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
    const openOnline = (key: string) => {
      if (id && itemType) router.push(trailerRouteHref({ target: { kind: "item", itemId: id, itemType }, start: key }) as Href);
    };
    const target = data?.target;
    const open = !target ? null
      : target.kind === "local" ? () => openPlayer(target.itemId)
        : target.kind === "relay" ? () => openOnline(nameOf(target.entry))
          : () => { void Linking.openURL(target.trailer.Url).catch(() => undefined); };
    return { open, extras: data?.extras ?? NONE, openOnline };
  }, [data, id, itemType, router]);
}
