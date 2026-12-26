import type { ReactNode } from "react";
import { useCallback } from "react";
import { recoPosterUrl, useJellyfinClient, useSendRecoFeedback } from "@tentacle-tv/api-client";
import { resolvePosterImage } from "@tentacle-tv/shared";
import { RecoReasonList } from "@/components/reco/RecoReasonList";
import { openTitleSheet } from "@/title/titleSheetStore";
import { CardSheetContext, type CardSheetNavigation } from "./cardSheetContext";
import type { CardSheetTarget } from "./cardSheetTarget";

interface Props {
  children: ReactNode;
  /** Navigation propre à la portée (la recherche) ; empiler sinon. */
  navigation?: CardSheetNavigation;
}

/**
 * LE PONT des cartes d'avant vers la feuille neuve (`title/titleSheetStore`) : elles tiennent encore un titre de Jellyfin
 * entier. Une carte refaite appelle `openTitleSheet` elle-même ; ce fichier part avec la dernière.
 */
export function CardSheetScope({ children, navigation }: Props) {
  const client = useJellyfinClient();
  const { mutate: judge } = useSendRecoFeedback();
  const open = useCallback((target: CardSheetTarget) => {
    const { item, title, reco } = target;
    const go = target.navigation ?? navigation;
    const why = reco && reco.reasons.length > 0 ? <RecoReasonList reasons={reco.reasons} /> : undefined;
    const onDismiss = reco ? () => judge({ itemKey: reco.key, action: "dismissed" }) : undefined;
    if (!item) {
      if (!reco) return;
      const poster = recoPosterUrl(reco, (id) => client.getImageUrl(id, "Primary", { width: 240, quality: 85 }));
      openTitleSheet({ key: `${reco.mediaType}:${reco.tmdbId}`, title, year: reco.year, poster, why, onDismiss });
      return;
    }
    if (target.local) {
      openTitleSheet({
        id: item.Id, title, poster: target.images?.poster,
        kept: {
          resume: (item.UserData?.PlayedPercentage ?? 0) > 0 && item.UserData?.Played !== true,
          watched: target.toggles?.states.watched ?? item.UserData?.Played === true,
          onWatched: () => target.toggles?.onToggle("watched"),
          play: () => go?.play(item.Id),
          open: target.variant === "landscape" && go ? () => go.open(item.Id) : undefined,
          manage: target.manage,
        },
      });
      return;
    }
    const image = resolvePosterImage(item, "series");
    openTitleSheet({
      id: item.Id, title, why, onDismiss, play: go?.play, open: go?.open,
      poster: image ? client.getImageUrl(image.id, image.type, { width: 240, quality: 85, ...(image.tag ? { tag: image.tag } : {}) }) : null,
    });
  }, [client, judge, navigation]);
  return <CardSheetContext.Provider value={open}>{children}</CardSheetContext.Provider>;
}
