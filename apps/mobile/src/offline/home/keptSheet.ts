/** L'appui long sur une carte de l'accueil hors ligne : la feuille d'un titre, nourrie de ce que l'appareil sait. */
import { router } from "expo-router";
import type { OfflineHomeCard } from "@tentacle-tv/core/generated/OfflineHomeCard";
import { openPlayer } from "@/player/openPlayer";
import { openTitleSheet } from "@/title/titleSheetStore";
import { artUri } from "../engine/deviceFiles";
import { markWatched } from "../parts/markWatched";
import { nameText, type Say } from "../parts/words";

/** Un film ou un épisode ; une série entière n'en a pas : sa fiche, puis ses épisodes. */
export function openKeptSheet(card: OfflineHomeCard, say: Say): void {
  if (card.episodes > 0) {
    router.push(`/media/${card.detailId}`);
    return;
  }
  openTitleSheet({
    id: card.itemId,
    title: nameText(card.name, say),
    poster: artUri(card.art.poster),
    kept: {
      resume: (card.percent ?? 0) > 0,
      watched: card.watched,
      onWatched: (on) => markWatched([card.itemId], on),
      play: () => openPlayer(card.playItemId),
      open: () => router.push(`/media/${card.detailId}`),
      manage: () => router.push({ pathname: "/on-device", params: { item: card.itemId } }),
    },
  });
}
