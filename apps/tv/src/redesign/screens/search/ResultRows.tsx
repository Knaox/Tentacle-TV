import { memo, useCallback, useMemo, type ReactNode } from "react";
import { Image, ScrollView, StyleSheet, Text, View } from "react-native";
import { renewalHead } from "@tentacle-tv/tv-core";
import type { CardModel } from "../../cards/cardTypes";
import { RENDER } from "../../render/renderProfile";
import { RowHeader } from "../../rows/RowHeader";
import { useRenewedRow } from "../../rows/rowStage";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import { ResultPoster, ResultTile, TileName } from "./ResultPoster";
import { RESULTS_CLIP, RESULTS_LEFT, RESULTS_RIGHT, TILE, type SearchPersonModel } from "./searchViewModel";

/**
 * Les rangées des résultats (artefact « Mue TV », `.row` et `.gl`) : un titre,
 * son compte à côté, des affiches nues de 186 × 279 à 24 l'une de l'autre. Les
 * personnes en plus de la première prennent la même forme, leur nom dessous :
 * un portrait seul ne dirait pas qui.
 */

/** Ce que la piste montre, de sa première affiche au bord de la colonne. */
const HEAD = renewalHead(1920 - RESULTS_RIGHT - RESULTS_LEFT, TILE.width + TILE.gap);

function Track({ title, count, children }: { title: string; count?: string; children: ReactNode }) {
  return (
    <>
      <RowHeader title={title} note={count} inset={RESULTS_CLIP} />
      <ScrollView horizontal showsHorizontalScrollIndicator={false} style={styles.track} contentContainerStyle={styles.content}>
        {children}
      </ScrollView>
    </>
  );
}

type OnCard = (sectionKey: string, card: CardModel) => void;

/** Ses gestionnaires sont liés à SA section une fois pour toutes : une frappe ne redessine que ce qui change. */
export const PosterRow = memo(function PosterRow({ sectionKey, rank, title, count, cards, onPressCard, onLongPressCard }: {
  sectionKey: string;
  /** Sa place parmi les rangées d'affiches (renouvellement échelonné, Android TV). */
  rank?: number;
  title: string;
  count?: string;
  cards: CardModel[];
  onPressCard?: OnCard;
  onLongPressCard?: OnCard;
}) {
  const press = useMemo(() => (onPressCard ? (card: CardModel) => onPressCard(sectionKey, card) : undefined), [onPressCard, sectionKey]);
  const hold = useMemo(() => (onLongPressCard ? (card: CardModel) => onLongPressCard(sectionKey, card) : undefined), [onLongPressCard, sectionKey]);
  const { shown, demand } = useRenewedRow(rank, cards, HEAD);
  return (
    <Track title={title} count={count}>
      {shown.map((card, index) => (
        // Android TV : clés par place, une frappe redessine les affiches au lieu de les remonter.
        <ResultPoster
          key={RENDER.recycleResultCards ? index : card.id}
          card={card}
          focusKey={`${sectionKey}:${index}`}
          onPress={press}
          onLongPress={hold}
          onFocus={demand}
        />
      ))}
    </Track>
  );
});

const Person = memo(function Person({ person, index, onOpen }: { person: SearchPersonModel; index: number; onOpen?: (person: SearchPersonModel) => void }) {
  const { ink, ink3 } = useSkin();
  const press = useCallback(() => onOpen?.(person), [onOpen, person]);
  const uri = person.imageUri;
  return (
    <ResultTile
      focusKey={`people:${index}`}
      label={`${person.name}, ${person.detail}`}
      onPress={press}
      picture={uri ? <Image key={uri} source={{ uri }} style={StyleSheet.absoluteFill} resizeMode="cover" fadeDuration={0} /> : <TileName>{person.initials}</TileName>}
    >
      <View style={styles.caption}>
        <Text style={[styles.name, { color: ink }]} numberOfLines={1}>{person.name}</Text>
        <Text style={[styles.detail, { color: ink3 }]} numberOfLines={1}>{person.detail}</Text>
      </View>
    </ResultTile>
  );
});

export const PeopleRow = memo(function PeopleRow({ title, count, people, onOpen }: {
  title: string;
  count?: string;
  people: SearchPersonModel[];
  onOpen?: (person: SearchPersonModel) => void;
}) {
  return (
    <Track title={title} count={count}>
      {people.map((person, index) => (
        <Person key={RENDER.recycleResultCards ? index : person.id} person={person} index={index} onOpen={onOpen} />
      ))}
    </Track>
  );
});

const styles = StyleSheet.create({
  // Le débord laisse la place au cadre blanc de l'affiche visée.
  track: { overflow: "visible" },
  content: { gap: TILE.gap, paddingLeft: RESULTS_CLIP, paddingRight: 44 },
  caption: { marginTop: 20 },
  name: { ...fonts.text[650], fontSize: 25, lineHeight: 34 },
  detail: { ...fonts.text[500], fontSize: 22, lineHeight: 30 },
});
