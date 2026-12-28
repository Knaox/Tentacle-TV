import { memo, useCallback } from "react";
import { useTranslation } from "react-i18next";
import { useRouter } from "expo-router";
import type { CardModel } from "@tentacle-tv/core/generated/CardModel";
import { PosterCard, WideCard, useKitSize } from "@/kit";
import { titleOfCard } from "@/title/titleAsks";
import { openTitleSheet } from "@/title/titleSheetStore";
import { useAimTitle } from "@/title/useAimTitle";
import { captionText, episodeOfText, noteText, posterName } from "./words";

/** `compact`, `normal`, `large` : la taille des cartes que le compte a choisie. */
const WIDTHS = { phone: { compact: 104, normal: 122, large: 146 }, pad: { compact: 128, normal: 150, large: 178 } } as const;
/** Les cartes couchées suivent le même réglage : « Prochains épisodes » est souvent la première rangée, et il n'y changeait rien. */
const WIDES = { phone: { compact: 200, normal: 236, large: 284 }, pad: { compact: 244, normal: 290, large: 344 } } as const;
export type CardDensity = keyof (typeof WIDTHS)["phone"];

export const densityOf = (raw: string | undefined): CardDensity => (raw === "compact" || raw === "large" ? raw : "normal");

export function usePosterWidth(density: CardDensity): number {
  return WIDTHS[useKitSize().pad ? "pad" : "phone"][density];
}

export function useWideWidth(density: CardDensity): number {
  return WIDES[useKitSize().pad ? "pad" : "phone"][density];
}

/** Commencé, pas fini : un titre vu n'a pas de barre. */
const startedPart = ({ progressPercent }: CardModel) => (progressPercent > 0 && progressPercent < 100 ? progressPercent / 100 : undefined);

export interface LibraryCardProps {
  card: CardModel;
  density?: CardDensity;
}

/** Une affiche de la bibliothèque : un appui ouvre sa fiche, un appui long sa feuille. */
export const LibraryPoster = memo(function LibraryPoster({ card, density = "normal" }: LibraryCardProps) {
  const { t, i18n } = useTranslation();
  const router = useRouter();
  const aim = useAimTitle();
  const width = usePosterWidth(density);
  const note = noteText(card.markers.communityRating, i18n.language);
  const seen = card.markers.statuses.includes("watched");
  const open = useCallback(() => router.push(`/media/${card.item.Id}${card.detailQuery}`), [router, card]);
  const hold = useCallback(() => openTitleSheet(titleOfCard(card)), [card]);
  return (
    <PosterCard
      title={posterName(card)} note={captionText(t, card)} picture={card.posterUrl} origin={`media:${card.item.Id}`} width={width}
      rating={note} seen={seen} progress={startedPart(card)}
      spoken={[note && t("homeMobile:noteSpoken", { note }), seen && t("homeMobile:seenSpoken")].filter(Boolean).join(", ") || undefined}
      onPressIn={() => aim(card.item.Id)} onPress={open} onLongPress={hold} holdLabel={t("homeMobile:moreGestures")}
    />
  );
});

/** Un épisode, couché : son nom, et de quelle série. */
export const LibraryWide = memo(function LibraryWide({ card, density = "normal" }: LibraryCardProps) {
  const { t } = useTranslation();
  const router = useRouter();
  const aim = useAimTitle();
  const width = useWideWidth(density);
  const open = useCallback(() => router.push(`/media/${card.item.Id}`), [router, card.item.Id]);
  const hold = useCallback(() => openTitleSheet(titleOfCard(card)), [card]);
  return (
    <WideCard
      title={card.item.Name} note={episodeOfText(t, card) ?? captionText(t, card)} picture={card.bannerUrl ?? card.posterUrl} still={card.resumeFrame}
      origin={`media:${card.item.Id}`} progress={startedPart(card)} width={width}
      onPressIn={() => aim(card.item.Id)} onPress={open} onLongPress={hold} holdLabel={t("homeMobile:moreGestures")}
    />
  );
});
