import { useCallback, useEffect, useLayoutEffect, useRef, useState, type RefObject } from "react";
import { OPEN_CARD_MOTION } from "@tentacle-tv/tv-core";
import type { CardModel } from "../cards/cardTypes";
import { usePreviewZoneStore } from "../cards/trailerPreviewPort";
import type { TrackHandle } from "../rows/CullingTrack";
import { useOpenedCard } from "./pageSections";

/**
 * Quand la carte d'une rangée s'ouvre, sur Android TV — la règle d'`OpenCard`
 * (`useOpened`) : le focus POSÉ (`OPEN_CARD_MOTION.delayMs`), son dessin se
 * monte, PUIS elle s'ouvre ; elle se ferme quand un autre élément de la page
 * prend le focus, et son dessin se démonte ensuite.
 *
 * Un focus qui passe ne coûte ici qu'une minuterie, annulée : aucun rendu, et la
 * scène de la page (ses détails, sa bande-annonce) n'apprend que les focus
 * posés. Elle les date de leur arrivée : ses délais à elle ne changent pas.
 */
interface Opened {
  /** Le titre ouvert : une vue recyclée ne garde pas l'ouverture du précédent. */
  id: string;
  closing: boolean;
}

/** Le dessin d'une carte refermée reste le temps qu'elle se referme, et un peu plus. */
const LEAVE_MS = OPEN_CARD_MOTION.openMs + 160;

export function useSlotOpening({ card, index, left, focusKey, track, onFocusCard }: {
  card: CardModel;
  index: number;
  /** Son bord gauche dans la piste, en points. */
  left: number;
  focusKey: string;
  track: RefObject<TrackHandle | null>;
  onFocusCard: (index: number, card: CardModel) => void;
}): { open: boolean; onTargetFocusChange: (focused: boolean) => void } {
  const hold = useOpenedCard();
  const scene = usePreviewZoneStore();
  const [opened, setOpened] = useState<Opened | null>(null);
  const latest = useRef({ card, index, onFocusCard });
  latest.current = { card, index, onFocusCard };
  const focused = useRef(false);
  const timer = useRef<ReturnType<typeof setTimeout> | null>(null);
  /** Le titre que la scène croit focalisé. */
  const told = useRef<string | null>(null);

  const close = useCallback(() => setOpened((now) => (now && !now.closing ? { ...now, closing: true } : now)), []);
  const leave = useCallback(() => {
    if (timer.current) clearTimeout(timer.current);
    timer.current = null;
    if (told.current !== null) scene?.dispatch({ type: "blurCard", id: told.current, at: Date.now() });
    told.current = null;
  }, [scene]);
  /** Le focus arrive sur ce titre : s'il tient, la scène l'apprend et la carte s'ouvre. */
  const arrive = useCallback(() => {
    leave();
    // Une affiche fantôme attend son titre : lui s'ouvrira, le focus déjà là.
    if (latest.current.card.ghost) return;
    const at = Date.now();
    timer.current = setTimeout(() => {
      timer.current = null;
      const { card: now } = latest.current;
      told.current = now.id;
      scene?.dispatch({ type: "focusCard", id: now.id, at }, now);
      setOpened({ id: now.id, closing: false });
    }, OPEN_CARD_MOTION.delayMs);
  }, [leave, scene]);
  const onTargetFocusChange = useCallback(
    (next: boolean) => {
      focused.current = next;
      if (!next) {
        leave();
        if (!hold) close();
        return;
      }
      arrive();
      latest.current.onFocusCard(latest.current.index, latest.current.card);
    },
    [arrive, leave, hold, close],
  );
  useEffect(() => leave, [leave]);
  // Une coche, une note : la scène suit le même titre, sans relancer son aperçu.
  useEffect(() => {
    if (told.current === card.id) scene?.refresh(card);
  }, [scene, card]);

  // Un autre titre sous le même focus (celui d'avant est parti de la liste, ou a changé de rang) : c'est lui qui arrive.
  const shown = useRef(card.id);
  useLayoutEffect(() => {
    if (shown.current === card.id) return;
    shown.current = card.id;
    if (focused.current) arrive();
  }, [card.id, arrive]);
  // Le titre OUVERT n'est plus ici : la rangée se referme sur sa place, sinon il y reste un trou.
  useLayoutEffect(() => {
    if (opened === null || opened.id === card.id) return;
    if (!opened.closing) track.current?.closeCard();
    setOpened(null);
  }, [opened, card.id, track]);

  const phase = opened === null || opened.id !== card.id ? "closed" : opened.closing ? "closing" : "open";
  useLayoutEffect(() => {
    if (phase === "open") {
      track.current?.openCard(left);
      hold?.(focusKey, close);
    }
    if (phase !== "closing") return undefined;
    track.current?.closeCard();
    const gone = setTimeout(() => setOpened((now) => (now?.closing ? null : now)), LEAVE_MS);
    return () => clearTimeout(gone);
  }, [phase, track, left, hold, focusKey, close]);
  // Retirée de la rangée pendant qu'elle est ouverte : de même.
  const live = useRef(false);
  live.current = phase === "open";
  useLayoutEffect(() => {
    const row = track.current;
    return () => {
      if (live.current) row?.closeCard();
    };
  }, [track]);
  return { open: phase !== "closed", onTargetFocusChange };
}
