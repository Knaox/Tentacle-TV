import { memo, useCallback, useEffect, useLayoutEffect, useMemo, useRef } from "react";
import { StyleSheet, View } from "react-native";
import { ROW_STAGING, rowHeadCards, trailerPreviewWarmWindow, type OpenCardMetrics } from "@tentacle-tv/tv-core";
import type { CardModel } from "../cards/cardTypes";
import { useCardPreviewWarm } from "../cards/trailerPreviewPort";
import { useFocusRest } from "../focus/focusRest";
import { NATIVE_RING } from "../focus/nativeRing";
import { mountProfile } from "../render/mountProfile";
import { RowHeader } from "../rows/RowHeader";
import { useRowRewindPort } from "../rows/rowRewindPort";
import { useStagedRow } from "../rows/rowStage";
import { useSkin } from "../skin/SkinProvider";
import { ghostCards } from "./ghostCards";
import { OpenTrack, openTrackLimit } from "./OpenTrack";
import { TRACK_VIEWPORT } from "./openTrackTypes";
import { PassedSection, useSectionFocus } from "./pageSections";

/**
 * Une rangée à cartes qui S'OUVRENT (tv-core `cards/openCard.ts`) — l'Accueil,
 * « Pour vous », les listes et les bibliothèques : son titre (et ce qu'on en
 * dit : le nombre de titres d'une rangée de bibliothèque, « À demander »), ses
 * affiches, et la carte focalisée ouverte en 16:9 au bord gauche (la section :
 * `rowRevealStart`), ses détails DANS la carte. La hauteur de la rangée est FIXE
 * (`metrics.rowHeight`) : un pas du focus ne remet rien en page. Le focus passé
 * plus bas, elle s'efface (`PassedSection`).
 *
 * Ses cartes et leur mouvement sont à la piste (`OpenTrack`). La rangée revient à
 * son début une fois sortie de l'écran (`rowRewindPort`, comme `MediaRow`), et se
 * monte par échelons (`rowStage`, Android TV). La clé de focus d'une carte est
 * `${rowKey}:${index}`.
 */

export interface OpenRowProps {
  rowKey: string;
  title: string;
  /** À côté du titre : le nombre de titres d'une rangée de bibliothèque, un mot (« À demander »), une phrase (« Collection de 8 films, 2 vus »). */
  count?: number | string;
  cards: CardModel[];
  metrics: OpenCardMetrics;
  inset: number;
  accessory?: React.ReactNode;
  stageRank?: number;
  /** Son rang parmi les sections de la page (`pageSections`). */
  rank?: number;
  /** Ses titres ne sont pas encore là : des affiches fantômes, à la même hauteur (rien ne bouge à leur arrivée). */
  pending?: boolean;
  /** Le focus approche de la dernière carte chargée : la suite. */
  onNearEnd?: () => void;
  onPressCard?: (card: CardModel) => void;
  onLongPressCard?: (card: CardModel) => void;
  onFocusCard?: (card: CardModel) => void;
}

/** À tant de cartes de la fin chargée, la suite est demandée. Android TV : une flèche tenue avale quatorze cartes
 *  par seconde, la suite doit être là avant le bout, sinon la course s'arrête net. */
const NEAR_END = NATIVE_RING ? 16 : 8;
/** Les affiches fantômes d'une rangée en attente. */
const PENDING_CARDS = 6;

export const OpenRow = memo(function OpenRow({
  rowKey, title, count, cards, metrics, inset, accessory, stageRank, rank, pending = false, onNearEnd, onPressCard, onLongPressCard, onFocusCard,
}: OpenRowProps) {
  const head = mountProfile().fitRowHeads ? rowHeadCards(TRACK_VIEWPORT - inset, metrics.step) : ROW_STAGING.headCards;
  // Android TV : une rangée en attente a déjà ses vues, vides ; ses titres ne font que les remplir.
  const expected = typeof count === "number" ? count : undefined;
  const ghosts = useMemo(() => ghostCards(expected), [expected]);
  const titles = pending && NATIVE_RING ? ghosts : cards;
  const { shown, demand, retire } = useStagedRow(stageRank, openTrackLimit(titles.length, metrics, inset), head);
  const onSectionFocus = useSectionFocus(rank);
  const rewind = useRowRewindPort();
  const toStart = useRef<() => void>(() => undefined);
  useEffect(() => rewind?.register(rowKey, () => toStart.current()), [rewind, rowKey]);
  // Les mêmes vues pour une autre rangée (`GroupRowsWindow`) : elle ne garde que sa tête.
  const drawn = useRef(rowKey);
  useLayoutEffect(() => {
    if (drawn.current === rowKey) return;
    drawn.current = rowKey;
    retire();
  }, [rowKey, retire]);
  const warm = useFocusRest(useCardPreviewWarm());
  const latest = useRef(cards);
  latest.current = cards;
  const nearEnd = useRef(onNearEnd);
  nearEnd.current = onNearEnd;

  const onItemFocus = useCallback(
    (index: number, card: CardModel) => {
      onSectionFocus(`${rowKey}:${index}`);
      if (mountProfile().rowTails === "eager" || index > 0) demand();
      if (index >= latest.current.length - NEAR_END) nearEnd.current?.();
      if (warm) {
        const [start, end] = trailerPreviewWarmWindow(index, latest.current.length);
        warm(latest.current.slice(start, end));
      }
      onFocusCard?.(card);
    },
    [onSectionFocus, rowKey, demand, warm, onFocusCard],
  );
  if (pending && !NATIVE_RING) return <PendingRow title={title} metrics={metrics} inset={inset} />;
  if (titles.length === 0 || shown === 0) return null;
  return (
    <PassedSection rank={rank}>
      <View style={{ height: metrics.rowHeight }}>
        <RowHeader title={title} note={pending ? undefined : count} inset={inset} accessory={pending ? undefined : accessory} />
        <OpenTrack rowKey={rowKey} cards={titles} shown={shown} metrics={metrics} inset={inset} toStart={toStart} onItemFocus={onItemFocus} onPressCard={onPressCard} onLongPressCard={onLongPressCard} />
      </View>
    </PassedSection>
  );
});

/** Une rangée en attente : son titre et des affiches fantômes, immobiles (rien ne s'anime au repos). */
function PendingRow({ title, metrics, inset }: { title: string; metrics: OpenCardMetrics; inset: number }) {
  const { fill } = useSkin();
  return (
    <View style={{ height: metrics.rowHeight }}>
      <RowHeader title={title} inset={inset} />
      <View style={[styles.pending, { paddingLeft: inset, gap: metrics.gap }]}>
        {Array.from({ length: PENDING_CARDS }, (_, i) => (
          <View key={i} style={{ width: metrics.posterWidth, height: metrics.height, borderRadius: metrics.posterRadius, backgroundColor: fill }} />
        ))}
      </View>
    </View>
  );
}

const styles = StyleSheet.create({
  pending: { flexDirection: "row", overflow: "hidden" },
});
