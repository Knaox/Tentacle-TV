import { memo, useCallback } from "react";
import { useTranslation } from "react-i18next";
import type { DiscoveryRecoCard } from "@tentacle-tv/core/generated/DiscoveryRecoCard";
import { useExternalTitleState } from "@/components/external/useExternalTitle";
import { PosterCard } from "@/kit";
import { usePosterWidth, type CardDensity } from "@/components/titles/LibraryCard";
import { matchText, noteText } from "@/components/titles/words";
import { titleOfReco } from "@/title/titleAsks";
import { openTitleSheet } from "@/title/titleSheetStore";
import { useAimTitle } from "@/title/useAimTitle";
import { recoKeyParts } from "./recoPage";
import { originOfAbsent } from "@/extensionViews/act/address";
import { useOpenReco } from "./useOpenReco";

interface RecoPosterProps {
  card: DiscoveryRecoCard;
  density: CardDensity;
  /** Pourquoi ce titre : la feuille le dit. */
  why?: string;
  onDismiss: (key: string) => void;
}

/**
 * Une recommandation : son affiche, sa correspondance. Un appui ouvre sa fiche (ou sa page chez l'extension qui la sert), un
 * appui long sa feuille, avec la raison et « Ne plus me proposer ».
 */
export const RecoPoster = memo(function RecoPoster(props: RecoPosterProps) {
  return props.card.jellyfinItemId === null ? <OnDemandPoster {...props} /> : <LibraryRecoPoster {...props} />;
});

function LibraryRecoPoster(props: RecoPosterProps) {
  const { t } = useTranslation();
  const { matchPercent, exploration, year } = props.card;
  const line = matchText(t, matchPercent) ?? (exploration ? t("reco:explorationBadge") : year ? String(year) : undefined);
  return <Card {...props} line={line} />;
}

/** Hors de la bibliothèque : l'extension qui la sert dit où en est sa demande. */
function OnDemandPoster(props: RecoPosterProps) {
  const { t } = useTranslation();
  const { canOpen } = useOpenReco();
  const state = useExternalTitleState(recoKeyParts(props.card.key));
  return <Card {...props} line={state?.badge?.label ?? t(canOpen(props.card) ? "reco:onDemandBadge" : "reco:unavailableHint")} />;
}

function Card({ card, density, why, onDismiss, line }: RecoPosterProps & { line: string | undefined }) {
  const { t, i18n } = useTranslation();
  const { open, canOpen } = useOpenReco();
  const aim = useAimTitle();
  const width = usePosterWidth(density);
  const note = noteText(card.voteAverage, i18n.language);
  const press = useCallback(() => open(card), [open, card]);
  const hold = useCallback(() => openTitleSheet(titleOfReco(card, { why, onDismiss: () => onDismiss(card.key) })), [card, why, onDismiss]);
  const libraryId = card.jellyfinItemId;
  return (
    <PosterCard
      title={card.title} note={line} picture={card.posterUrl} rating={note} width={width}
      origin={card.jellyfinItemId ? `media:${card.jellyfinItemId}` : originOfAbsent(card.key)}
      spoken={[note && t("homeMobile:noteSpoken", { note }), why].filter(Boolean).join(", ") || undefined}
      onPressIn={libraryId ? () => aim(libraryId) : undefined}
      onPress={canOpen(card) ? press : undefined} onLongPress={hold} holdLabel={t("homeMobile:moreGestures")}
    />
  );
}
