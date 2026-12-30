import { memo, useCallback, useState } from "react";
import { StyleSheet, Text, View, type LayoutChangeEvent } from "react-native";
import type { CardModel } from "../cards/cardTypes";
import { Reveal } from "../motion/Reveal";
import { ZoneSynopsis } from "../previewZone/ZoneSynopsis";
import { useSkin } from "../skin/SkinProvider";
import { DisplayTitle } from "../text/DisplayTitle";
import { fonts } from "../theme/tokens";
import { flapLine, isActionHint } from "./flapText";
import { OpenFlapFoot } from "./OpenFlapFoot";
import { useCardDetails } from "./useCardDetails";

/**
 * Le RABAT de la carte ouverte, à droite de l'affiche, dans la couleur du
 * film : le titre condensé, pourquoi il est là, l'année, la durée et le genre,
 * le résumé en phrases entières (jamais un « … » au milieu d'un mot), et au
 * pied son état (`OpenFlapFoot`).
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

export const OpenFlap = memo(function OpenFlap({ card, width, height, focused, okHint }: {
  card: CardModel;
  width: number;
  height: number;
  focused: boolean;
  okHint?: string;
}) {
  const { ink2, ink3, key } = useSkin();
  const details = useCardDetails(card.id);
  const scale = height / BASE.height;
  const inner = width - 2 * PAD.x;
  const size = Math.max(MIN_TEXT, Math.round(BASE.text * scale));
  const line = Math.round(size * LEADING);
  const small = { fontSize: Math.max(MIN_TEXT, Math.round(BASE.line * Math.min(scale, 1.1))), lineHeight: line + 4 };
  // Les lignes que le résumé peut prendre : la place entre la ligne et le pied.
  const [room, setRoom] = useState(0);
  const onRoom = useCallback((event: LayoutChangeEvent) => setRoom(Math.floor(event.nativeEvent.layout.height)), []);
  const lines = Math.floor(room / line);
  const synopsis = details?.synopsis ?? card.absent?.overview;
  const reason = isActionHint(card.focusNote) ? undefined : card.focusNote;
  const facts = flapLine(card.subtitle, card.remaining, details?.meta ?? []);
  return (
    <View style={[styles.flap, { width, height }]}>
      <DisplayTitle width={inner} max={Math.round(BASE.title * scale)} lines={2}>{card.title}</DisplayTitle>
      <View>
        {reason ? <Text style={[styles.reason, small, { color: key }]} numberOfLines={2}>{reason}</Text> : null}
        {facts ? <Text style={[styles.facts, small, { color: ink3 }]} numberOfLines={2}>{facts}</Text> : null}
      </View>
      <View style={styles.room} onLayout={onRoom}>
        <Reveal shown={synopsis !== undefined && lines > 0}>
          {synopsis ? <ZoneSynopsis synopsis={synopsis} lines={lines} width={inner} textStyle={[styles.synopsis, { color: ink2, fontSize: size, lineHeight: line }]} /> : null}
        </Reveal>
      </View>
      <OpenFlapFoot card={card} focused={focused} size={size} okHint={okHint} />
    </View>
  );
});

const styles = StyleSheet.create({
  flap: { paddingHorizontal: PAD.x, paddingTop: PAD.top, paddingBottom: PAD.bottom, gap: 12 },
  reason: { ...fonts.text[650] },
  facts: { ...fonts.text[500] },
  room: { flex: 1, overflow: "hidden" },
  synopsis: { ...fonts.text[500] },
});
