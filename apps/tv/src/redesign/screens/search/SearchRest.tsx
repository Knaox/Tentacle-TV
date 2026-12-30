import { memo, useCallback } from "react";
import { ScrollView, StyleSheet, Text, View } from "react-native";
import { Chip } from "../../controls/Chip";
import { FocusSection, type FocusSectionReveal } from "../../focus/FocusSection";
import { ListRow } from "../../list/ListRow";
import { Rise } from "../../motion/rise";
import { useSkin } from "../../skin/SkinProvider";
import { text } from "../../theme/tokens";
import { useForcedFocusReveal } from "../shared/useForcedFocusReveal";
import { RESULTS_CLIP, RESULTS_WIDTH, SEARCH_TOP, type SearchRestModel } from "./searchViewModel";

/**
 * La recherche au repos (artefact « Mue TV », `rest`) : les recherches récentes,
 * une ligne chacune, puis huit genres en pastilles, sur deux rangs de quatre.
 *
 * Clés : `recent:0`…, `genre:0`… ; les deux groupes sont des sections
 * (`section:recent`, `section:genre`) : HAUT / BAS de l'un à l'autre au plus
 * proche, et d'une ligne à la suivante.
 */

const NEAREST: FocusSectionReveal = { mode: "nearest" };
/** La colonne de droite monte après celle du clavier. Ses deux groupes partent ensemble, chacun sur sa petite surface. */
const PART = 1;
const PER_LINE = 4;
const LINES = 2;

const Recent = memo(function Recent({ query, index, onPick }: { query: string; index: number; onPick?: (query: string) => void }) {
  const press = useCallback(() => onPick?.(query), [onPick, query]);
  return <ListRow focusKey={`recent:${index}`} icon="history" title={query} onPress={press} />;
});

const Genre = memo(function Genre({ name, index, onPick }: { name: string; index: number; onPick?: (name: string) => void }) {
  const press = useCallback(() => onPick?.(name), [onPick, name]);
  return <Chip focusKey={`genre:${index}`} label={name} onPress={press} />;
});

export const SearchRest = memo(function SearchRest({ rest, onPickRecent, onPickGenre }: {
  rest: SearchRestModel;
  onPickRecent?: (query: string) => void;
  onPickGenre?: (name: string) => void;
}) {
  const { ink } = useSkin();
  const { scrollRef, sectionLayout, onViewportLayout } = useForcedFocusReveal();
  const lines = Array.from({ length: LINES }, (_, line) => rest.genres.slice(line * PER_LINE, (line + 1) * PER_LINE)).filter((line) => line.length > 0);
  return (
    <ScrollView ref={scrollRef} contentContainerStyle={styles.content} showsVerticalScrollIndicator={false} onLayout={onViewportLayout}>
      {rest.recents.length > 0 ? (
        <FocusSection focusKey="section:recent" reveal={NEAREST} style={styles.recents} onLayout={sectionLayout("recent", ["recent"])}>
          <Rise index={PART}>
            <Text style={[text.d3, styles.recentsTitle, { color: ink }]}>{rest.recentsTitle}</Text>
            {rest.recents.map((query, index) => (
              <Recent key={query} query={query} index={index} onPick={onPickRecent} />
            ))}
          </Rise>
        </FocusSection>
      ) : null}
      {lines.length > 0 ? (
        <FocusSection focusKey="section:genre" reveal={NEAREST} onLayout={sectionLayout("genre", ["genre"])}>
          <Rise index={PART}>
            <Text style={[text.d3, styles.genresTitle, { color: ink }]}>{rest.genresTitle}</Text>
            {lines.map((line, row) => (
              <View key={row} style={styles.line}>
                {line.map((name, at) => (
                  <Genre key={name} name={name} index={row * PER_LINE + at} onPick={onPickGenre} />
                ))}
              </View>
            ))}
          </Rise>
        </FocusSection>
      ) : null}
    </ScrollView>
  );
});

const styles = StyleSheet.create({
  content: { paddingTop: SEARCH_TOP, paddingLeft: RESULTS_CLIP, paddingBottom: 90 },
  recents: { width: RESULTS_WIDTH, marginBottom: 44 },
  // `text.d3` porte déjà sa marge négative : elle s'ajoute à celle de l'artefact.
  recentsTitle: { marginBottom: 12 + (text.d3.marginVertical as number) },
  genresTitle: { marginBottom: 22 + (text.d3.marginVertical as number) },
  // Des noms de genres longs passent à la ligne plutôt que de sortir de la colonne.
  line: { flexDirection: "row", flexWrap: "wrap", gap: 16, marginBottom: 16 },
});
