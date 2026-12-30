import { memo, useCallback, useMemo, useState } from "react";
import { StyleSheet, Text, View, type LayoutChangeEvent } from "react-native";
import type { CardModel } from "../cards/cardTypes";
import { useSkin } from "../skin/SkinProvider";
import { DisplayTitle } from "../text/DisplayTitle";
import { fonts } from "../theme/tokens";
import { FlapSynopsis } from "./FlapSynopsis";
import { cutTitle, isActionHint } from "./flapText";
import { OpenFlapFoot } from "./OpenFlapFoot";
import { useCardDetails } from "./useCardDetails";

/**
 * Le RABAT de la carte ouverte (artefact « Mue TV », `.flap`), dans la couleur
 * du film : le titre condensé, pourquoi il est là, « 1958 · 2 h 08 · Thriller »,
 * le résumé, et au pied la note et les états. Rien d'autre.
 *
 * Tout est là dès l'ouverture quand la liste le savait ; un titre dont elle ne
 * savait pas le résumé le reçoit quand le focus a tenu (`useCardDetails`), dans
 * la place qui l'attendait : rien ne bouge.
 *
 * Les tailles sont celles de l'artefact pour une carte de 420 points de haut ;
 * une carte plus petite ou plus grande les suit, jamais sous 22.
 */
const BASE = { height: 420, title: 46, text: 24, line: 28 } as const;
const PAD = { x: 32, top: 32, bottom: 28 } as const;
const MIN_TEXT = 22;
/** L'interligne du résumé, et celui du reste. */
const LEADING = { text: 1.38, line: 1.42 } as const;
const MAX_LINES = 4;
/** Les lignes du titre, avant de rapetisser ; ici plus serré qu'un titre de rangée (0,98 au lieu de 1,05). */
const TITLE_LINES = 2;
const TITLE_TIGHTER = 0.07;

export const OpenFlap = memo(function OpenFlap({ card, width, height }: { card: CardModel; width: number; height: number }) {
  const { ink2, ink3, key } = useSkin();
  const details = useCardDetails(card.id);
  const scale = height / BASE.height;
  const inner = width - 2 * PAD.x;
  const titleMax = Math.round(BASE.title * scale);
  const title = useMemo(() => cutTitle(card.title, titleMax, inner, TITLE_LINES), [card.title, titleMax, inner]);
  const size = Math.max(MIN_TEXT, Math.round(BASE.text * scale));
  const leading = Math.round(size * LEADING.text);
  const lineSize = Math.max(MIN_TEXT, Math.round(BASE.line * scale));
  const line = { fontSize: lineSize, lineHeight: Math.round(lineSize * LEADING.line) };
  // Les lignes que le résumé peut prendre : la place entre la ligne d'infos et le pied.
  const [room, setRoom] = useState(0);
  const onRoom = useCallback((event: LayoutChangeEvent) => setRoom(Math.floor(event.nativeEvent.layout.height)), []);
  const lines = Math.min(MAX_LINES, Math.floor(room / leading));
  const synopsis = (card.synopsis ?? details?.synopsis ?? card.absent?.overview)?.trim() || undefined;
  const reason = isActionHint(card.focusNote) ? undefined : card.focusNote;
  const facts = card.facts ?? card.subtitle;
  return (
    <View style={[styles.flap, { width, height }]}>
      <DisplayTitle width={inner} max={titleMax} lines={TITLE_LINES} style={{ marginBottom: -Math.round(titleMax * TITLE_TIGHTER) }}>{title}</DisplayTitle>
      <View>
        {reason ? <Text style={[styles.reason, line, { color: key }]} numberOfLines={2}>{reason}</Text> : null}
        {facts ? <Text style={[styles.facts, line, { color: ink3 }]} numberOfLines={2}>{facts}</Text> : null}
      </View>
      <View style={styles.room} onLayout={onRoom}>
        {synopsis && lines > 0 ? <FlapSynopsis synopsis={synopsis} lines={lines} width={inner} style={{ color: ink2, fontSize: size, lineHeight: leading }} /> : null}
      </View>
      <OpenFlapFoot card={card} size={size} />
    </View>
  );
});

const styles = StyleSheet.create({
  flap: { paddingHorizontal: PAD.x, paddingTop: PAD.top, paddingBottom: PAD.bottom, gap: 12 },
  reason: { ...fonts.text[650] },
  facts: { ...fonts.text[500] },
  room: { flex: 1, overflow: "hidden" },
});
