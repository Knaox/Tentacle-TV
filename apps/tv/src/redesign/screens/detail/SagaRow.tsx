import { memo, useCallback, useState } from "react";
import { ScrollView, StyleSheet, Text, View } from "react-native";
import { TV_STAGE } from "@tentacle-tv/theme";
import { CardFocusFooter } from "../../cards/CardFocusFooter";
import { cardIndexOf } from "../../cards/cardFocusKeys";
import { MediaCard } from "../../cards/MediaCard";
import { FocusSection } from "../../focus/FocusSection";
import { useForcedFocusKey } from "../../focus/focusPreview";
import { useStagedRow } from "../../rows/rowStage";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import { DETAIL_LEFT } from "./DetailSection";
import type { SagaEntryModel } from "./detailTypes";

/**
 * La saga d'un film, dans l'ordre de TMDB : les affiches des volets de la
 * bibliothèque (leurs marqueurs), et à leur rang ceux qui manquent — leur
 * affiche TMDB grisée et un badge (`card.absent`, `AbsentArtwork`), ou, sans
 * affiche, un cadre qui écrit leur titre et leur année. Sous chaque carte, le
 * titre puis « Volet 2 · Cette fiche », la mention (Cette fiche, Reprendre,
 * À suivre) à la couleur vive du titre. Le film ouvert reste focalisable, inerte.
 *
 * Contrat : `useSagaView` → `buildSagaView` (ordre, rangs, mentions),
 * `sagaTitle` / `sagaSummary` / `sagaLabel`. Les volets absents viennent des
 * `parts` de TMDB (`/api/sagas`). Un volet `holdable: false` n'a pas d'appui
 * maintenu, et ne l'annonce pas. Groupe de focus : `detail:saga` ; éléments
 * `saga:<i>`.
 */

function Caption({ entry, width, focused, hold }: { entry: SagaEntryModel; width: number; focused: boolean; hold: boolean }) {
  const { ink, ink3, key } = useSkin();
  const rank = entry.rank ?? null;
  const cue = entry.cue ?? null;
  return (
    <View style={styles.caption}>
      <Text style={[styles.title, { color: ink }]} numberOfLines={1}>{entry.card.title}</Text>
      <Text style={[styles.label, { color: ink3 }]} numberOfLines={1}>
        {rank}
        {rank && cue ? " · " : ""}
        {cue ? <Text style={[styles.cue, { color: key }]}>{cue}</Text> : null}
      </Text>
      <CardFocusFooter note={focused ? entry.card.focusNote : undefined} hold={hold} width={Math.round(width * 1.5)} />
    </View>
  );
}

interface SagaEntryProps {
  entry: SagaEntryModel;
  index: number;
  width: number;
  onOpen?: (entry: SagaEntryModel) => void;
  onLongPress?: (entry: SagaEntryModel) => void;
  onFocusChange: (focused: boolean) => void;
}

/**
 * Un volet : son affiche (`MediaCard`, grisée s'il est absent) garde son
 * focus pour elle ; le volet le suit dans SON état, pour sa légende — un pas
 * du focus ne redessine que les deux volets qu'il quitte et qu'il atteint,
 * jamais la rangée.
 */
const SagaEntry = memo(function SagaEntry({ entry, index, width, onOpen, onLongPress, onFocusChange }: SagaEntryProps) {
  const [native, setNative] = useState(false);
  const forced = useForcedFocusKey();
  const focused = forced !== null ? cardIndexOf(forced, "saga") === index : native;
  const focusChange = useCallback(
    (next: boolean) => {
      setNative(next);
      onFocusChange(next);
    },
    [onFocusChange],
  );
  const press = onOpen && !entry.current ? () => onOpen(entry) : undefined;
  const hold = onLongPress && entry.holdable !== false ? () => onLongPress(entry) : undefined;
  return (
    <View style={{ width }}>
      <MediaCard
        card={entry.card}
        variant="poster"
        hideCaption
        width={width}
        focusKey={`saga:${index}`}
        onPress={press}
        onLongPress={hold}
        onFocusChange={focusChange}
      />
      <Caption entry={entry} width={width} focused={focused} hold={focused && hold !== undefined} />
    </View>
  );
});

export const SagaRow = memo(function SagaRow({
  entries,
  width,
  stageRank,
  onOpen,
  onLongPress,
  onFocusChange,
}: {
  entries: SagaEntryModel[];
  /** La largeur d'une affiche. */
  width: number;
  /** Sa place dans une page échelonnée (`rowStage`, Android TV). */
  stageRank?: number;
  onOpen?: (entry: SagaEntryModel) => void;
  onLongPress?: (entry: SagaEntryModel) => void;
  onFocusChange?: (focused: boolean) => void;
}) {
  const { shown, demand } = useStagedRow(stageRank, entries.length);
  const onItemFocus = useCallback(
    (focused: boolean) => {
      if (focused) demand();
      onFocusChange?.(focused);
    },
    [demand, onFocusChange],
  );
  return (
    <FocusSection focusKey="detail:saga">
      <ScrollView horizontal showsHorizontalScrollIndicator={false} style={styles.track} contentContainerStyle={styles.content}>
        {entries.slice(0, shown).map((entry, index) => (
          <SagaEntry key={entry.key} entry={entry} index={index} width={width} onOpen={onOpen} onLongPress={onLongPress} onFocusChange={onItemFocus} />
        ))}
      </ScrollView>
    </FocusSection>
  );
});

const styles = StyleSheet.create({
  track: { overflow: "visible" },
  content: { gap: TV_STAGE.row.gap, paddingLeft: DETAIL_LEFT, paddingRight: TV_STAGE.safe.x, paddingTop: 12, paddingBottom: 24 },
  // Sous le cadre du focus et l’agrandissement d’une affiche de 420.
  caption: { marginTop: 28 },
  title: { ...fonts.text[650], fontSize: 27, lineHeight: 36 },
  label: { ...fonts.text[500], fontSize: 24, lineHeight: 32 },
  cue: { ...fonts.text[650], fontSize: 24 },
});
