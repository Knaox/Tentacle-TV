import { memo, useCallback, useMemo, useState } from "react";
import { StyleSheet, Text, View, type LayoutChangeEvent } from "react-native";
import { CardHoldHint } from "../cards/CardHoldHint";
import type { CardModel } from "../cards/cardTypes";
import { Reveal } from "../motion/Reveal";
import { useSkin } from "../skin/SkinProvider";
import { DisplayTitle } from "../text/DisplayTitle";
import { fonts } from "../theme/tokens";
import { FlapSynopsis } from "./FlapSynopsis";
import { cutTitle, flapLine, isActionHint } from "./flapText";
import { OpenFlapFoot } from "./OpenFlapFoot";
import { useCardDetails } from "./useCardDetails";

/**
 * Le RABAT de la carte ouverte, à droite de l'affiche, dans la couleur du
 * film : le titre condensé, pourquoi il est là, l'année, la durée et le genre,
 * le résumé (jamais coupé dans un mot), et au pied son état (`OpenFlapFoot`),
 * puis « Maintenir OK : plus d'options » — rien d'autre ne l'apprendrait.
 *
 * Le titre, la raison et la légende sont là dès l'ouverture ; les détails
 * arrivent quand le focus a tenu et complètent la ligne, le résumé entre en
 * fondu dans la place qui reste. Le pied ne bouge jamais.
 *
 * Les tailles sont celles de l'artefact pour une carte de 420 points de haut ;
 * une carte plus petite ou plus grande les suit, jamais sous 22.
 */
const BASE = { height: 420, title: 46, text: 24, line: 27 } as const;
const PAD = { x: 32, top: 32, bottom: 28 } as const;
const MIN_TEXT = 22;
/** L'interligne du texte courant. */
const LEADING = 1.38;
/** Le résumé, au plus : au-delà, le rabat n'est plus qu'un pavé. */
const MAX_LINES = 4;
/** …et au moins : une ligne seule ne raconte rien. */
const MIN_LINES = 2;
/** Les lignes du titre, avant de rapetisser. */
const TITLE_LINES = 2;

export const OpenFlap = memo(function OpenFlap({ card, width, height, focused, okHint, hold }: {
  card: CardModel;
  width: number;
  height: number;
  focused: boolean;
  okHint?: string;
  /** La carte s'ouvre par l'appui maintenu : le dire. */
  hold: boolean;
}) {
  const { ink2, ink3, key } = useSkin();
  const details = useCardDetails(card.id);
  const scale = height / BASE.height;
  const inner = width - 2 * PAD.x;
  const titleMax = Math.round(BASE.title * scale);
  const title = useMemo(() => cutTitle(card.title, titleMax, inner, TITLE_LINES), [card.title, titleMax, inner]);
  const size = Math.max(MIN_TEXT, Math.round(BASE.text * scale));
  const line = Math.round(size * LEADING);
  const small = { fontSize: Math.max(MIN_TEXT, Math.round(BASE.line * Math.min(scale, 1.1))), lineHeight: line + 4 };
  // Les lignes que le résumé peut prendre : la place entre la ligne et le pied.
  const [room, setRoom] = useState(0);
  const onRoom = useCallback((event: LayoutChangeEvent) => setRoom(Math.floor(event.nativeEvent.layout.height)), []);
  const lines = Math.min(MAX_LINES, Math.floor(room / line));
  const synopsis = (details?.synopsis ?? card.absent?.overview)?.trim() || undefined;
  const reason = isActionHint(card.focusNote) ? undefined : card.focusNote;
  // Un titre absent : son année ; l'état de sa demande est au pied.
  const facts = flapLine(card.subtitle, card.progress !== undefined, card.absent ? [] : details?.meta ?? []);
  return (
    <View style={[styles.flap, { width, height }]}>
      <DisplayTitle width={inner} max={titleMax} lines={TITLE_LINES}>{title}</DisplayTitle>
      <View>
        {reason ? <Text style={[styles.reason, small, { color: key }]} numberOfLines={2}>{reason}</Text> : null}
        {facts ? <Text style={[styles.facts, small, { color: ink3 }]} numberOfLines={2}>{facts}</Text> : null}
      </View>
      <View style={styles.room} onLayout={onRoom}>
        <Reveal shown={synopsis !== undefined && lines >= MIN_LINES}>
          {synopsis ? <FlapSynopsis synopsis={synopsis} lines={lines} width={inner} style={{ color: ink2, fontSize: size, lineHeight: line }} /> : null}
        </Reveal>
      </View>
      <OpenFlapFoot card={card} focused={focused} size={size} okHint={okHint} />
      {hold ? <CardHoldHint /> : null}
    </View>
  );
});

const styles = StyleSheet.create({
  flap: { paddingHorizontal: PAD.x, paddingTop: PAD.top, paddingBottom: PAD.bottom, gap: 12 },
  reason: { ...fonts.text[650] },
  facts: { ...fonts.text[500] },
  room: { flex: 1, overflow: "hidden" },
});
