import { memo, useCallback } from "react";
import { useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreQuery } from "@tentacle-tv/api-client";
import type { LibraryFicheCard } from "@tentacle-tv/core/generated/LibraryFicheCard";
import type { LibraryFicheRow } from "@tentacle-tv/core/generated/LibraryFicheRow";
import type { LibraryFicheView } from "@tentacle-tv/core/generated/LibraryFicheView";
import { Grid, PosterCard, Rail, Section, useKitSize, WaitingRail } from "@/kit";
import { openTitleSheet } from "@/title/titleSheetStore";
import { titleOfFicheCard } from "@/title/titleAsks";
import { useAimTitle } from "@/title/useAimTitle";
import { noteText } from "@/components/titles/words";

/** Une affiche d'une rangée de fiche : elle s'ouvre, elle a sa feuille. */
export const FichePoster = memo(function FichePoster({ card, note, width }: { card: LibraryFicheCard; note?: string; width?: number }) {
  const { t, i18n } = useTranslation("titleMobile");
  const router = useRouter();
  const aim = useAimTitle();
  const started = card.progressPercent > 0 && !card.watched;
  return (
    <PosterCard
      title={card.name} note={note ?? (card.year ? String(card.year) : undefined)} picture={card.imageUrl} origin={`media:${card.id}`} width={width}
      // La barre d'avancement prend la place de la note : les deux se chevauchaient.
      rating={card.communityRating && !started ? noteText(card.communityRating, i18n.language) : undefined}
      seen={card.watched} progress={started ? card.progressPercent / 100 : undefined}
      spoken={card.watched ? t("watched") : undefined} holdLabel={t("moreGestures")}
      onPressIn={() => aim(card.id)} onPress={() => router.push(`/media/${card.id}`)} onLongPress={() => openTitleSheet(titleOfFicheCard(card))}
    />
  );
});

const keyOf = (card: LibraryFicheCard) => card.id;

interface PosterRowProps {
  title: string;
  row: LibraryFicheRow;
}

/** Une rangée d'affiches demandée au moteur. Vide ou refusée : elle n'existe pas, ni titre ni place. */
function PosterRow({ title, row }: PosterRowProps) {
  const { pad } = useKitSize();
  const { data, status } = useCoreQuery({ domain: "library", type: "ficheRow", row });
  const render = useCallback((card: LibraryFicheCard) => <FichePoster card={card} />, []);
  const width = pad ? 150 : 122;
  if (status === "loading") return <Section title={title}><WaitingRail width={width} height={width * 1.5} /></Section>;
  if (!data || data.length === 0) return null;
  return <Section title={title}><Rail items={data} keyOf={keyOf} itemWidth={width} render={render} /></Section>;
}

/** Ce qui suit le titre : les siens (la collection qui le contient), puis ceux qui lui ressemblent. */
export const RelatedRows = memo(function RelatedRows({ view }: { view: LibraryFicheView }) {
  const { t } = useTranslation("titleMobile");
  // Un épisode ressemble à ce que sa SÉRIE est.
  const itemId = view.kind === "Episode" && view.seriesId ? view.seriesId : view.id;
  return (
    <>
      <IncludedIn title={t("includedIn")} itemId={view.id} />
      <PosterRow title={t("similar")} row={{ kind: "similar", itemId }} />
    </>
  );
});

/** « Fait partie de » : rare, et sans attente visible. Son titre ne paraît qu'avec elle. */
function IncludedIn({ title, itemId }: { title: string; itemId: string }) {
  const { data } = useCoreQuery({ domain: "library", type: "ficheRow", row: { kind: "includedIn", itemId } });
  const render = useCallback((card: LibraryFicheCard) => <FichePoster card={card} />, []);
  if (!data || data.length === 0) return null;
  return <Section title={title}><Rail items={data} keyOf={keyOf} render={render} /></Section>;
}

/** Le contenu d'une collection : tout, en grille, juste sous son titre. */
export const CollectionGrid = memo(function CollectionGrid({ id }: { id: string }) {
  const { t } = useTranslation("titleMobile");
  const { data, status } = useCoreQuery({ domain: "library", type: "ficheRow", row: { kind: "collection", boxSetId: id } });
  const render = useCallback((card: LibraryFicheCard, width: number) => <FichePoster card={card} width={width} />, []);
  if (status !== "loading" && (!data || data.length === 0)) return null;
  return (
    <Section title={t("collection")}>
      {data ? <Grid items={data} keyOf={keyOf} render={render} /> : <WaitingRail width={110} height={165} />}
    </Section>
  );
});
