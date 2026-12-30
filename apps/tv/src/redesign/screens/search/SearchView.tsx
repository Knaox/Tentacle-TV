import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { AmbientBackdrop } from "../../background/AmbientBackdrop";
import type { CardModel } from "../../cards/cardTypes";
import { NEUTRAL_PALETTE } from "../../color/artworkPalette";
import { FocusGroup } from "../../focus/FocusGroup";
import { Icon } from "../../icons/Icon";
import { PageBody } from "../../motion/PageBody";
import { Rise, RiseGroup } from "../../motion/rise";
import { NavRail, type NavRailProps } from "../../nav/NavRail";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import { SearchEmpty } from "./SearchEmpty";
import { SearchField } from "./SearchField";
import { SearchKeyboard } from "./SearchKeyboard";
import { SearchLoading } from "./SearchLoading";
import { SearchRest } from "./SearchRest";
import { SearchResults } from "./SearchResults";
import {
  INPUT_LEFT,
  RESULTS_CLIP,
  RESULTS_LEFT,
  RESULTS_RIGHT,
  SEARCH_TOP,
  type SearchContentModel,
  type SearchFacetModel,
  type SearchInputLabels,
  type SearchPersonModel,
} from "./searchViewModel";

/**
 * La recherche (artefact « Mue TV », pages 25 et 26, `searchp`) : à gauche la
 * requête en grandes lettres, le clavier et la phrase de la dictée, rien
 * d'autre ; à droite ce qu'elle trouve. Les deux colonnes montent à l'arrivée ;
 * un résultat, lui, paraît d'un coup. Le fond reste à Tentacle : la couleur d'un
 * film est celle de sa ligne.
 *
 * Contrat, tout arrive résolu, la vue ne fait que dessiner et rappeler :
 * - `content` : `idle` (rien de tapé), `results` (`searchPageSections`),
 *   `empty` (rien ne répond), `loading` (la première réponse tarde) ;
 * - `dictation` : `system` (le champ ouvre le clavier système, sa dictée),
 *   `systemAndKey` (Android TV : de même, l'app sait aussi écouter), `key`
 *   (l'app seule : sa touche micro s'ajoute au clavier) ;
 * - la mémorisation (`pushRecentSearch`) et la navigation restent à l'écran.
 *
 * Clés de groupe : `search:input` (champ, clavier) et `search:results` (la
 * colonne de droite) : chacune garde le dernier élément visité, pour qu'aller et
 * venir de l'une à l'autre ne perde pas sa place.
 */

export interface SearchViewProps {
  nav: NavRailProps;
  query: string;
  content: SearchContentModel;
  labels: SearchInputLabels;
  dictation: "system" | "key" | "systemAndKey";
  /** Le micro de l'app écoute. */
  listening?: boolean;
  onPressField?: () => void;
  onKey?: (char: string) => void;
  onSpace?: () => void;
  onDelete?: () => void;
  onClear?: () => void;
  onMic?: () => void;
  onPickRecent?: (query: string) => void;
  onPickGenre?: (name: string) => void;
  onOpenTop?: () => void;
  onLongPressTop?: () => void;
  onPressCard?: (sectionKey: string, card: CardModel) => void;
  onLongPressCard?: (sectionKey: string, card: CardModel) => void;
  onOpenPerson?: (person: SearchPersonModel) => void;
  onOpenFacet?: (facet: SearchFacetModel) => void;
}

/** Par où dicter : une phrase sous le clavier, jamais focalisable. */
function Dictation({ label }: { label: string }) {
  const { ink3 } = useSkin();
  return (
    <View style={styles.dictation}>
      <Icon name="message" size={27.6} color={ink3} />
      <Text style={[styles.dictationText, { color: ink3 }]} numberOfLines={1}>{label}</Text>
    </View>
  );
}

function Content(props: SearchViewProps) {
  const { content } = props;
  switch (content.kind) {
    case "idle":
      return <SearchRest rest={content.rest} onPickRecent={props.onPickRecent} onPickGenre={props.onPickGenre} />;
    case "loading":
      return <SearchLoading label={content.label} />;
    case "empty":
      return <SearchEmpty title={content.title} hint={content.hint} />;
    case "results":
      return (
        <SearchResults
          sections={content.sections}
          onOpenTop={props.onOpenTop}
          onLongPressTop={props.onLongPressTop}
          onPressCard={props.onPressCard}
          onLongPressCard={props.onLongPressCard}
          onOpenPerson={props.onOpenPerson}
          onOpenFacet={props.onOpenFacet}
        />
      );
  }
}

export const SearchView = memo(function SearchView(props: SearchViewProps) {
  const { nav, query, labels, dictation, listening } = props;
  const { bg } = useSkin();
  return (
    <View style={[styles.root, { backgroundColor: bg }]}>
      <AmbientBackdrop palette={NEUTRAL_PALETTE} />
      <PageBody pushed={nav.expanded}>
        <RiseGroup>
          <Rise index={0} style={styles.input}>
            <FocusGroup focusKey="search:input">
              <SearchField query={query} placeholder={labels.placeholder} label={labels.field} onPress={props.onPressField} />
              <View style={styles.keyboard}>
                <SearchKeyboard
                  labels={labels}
                  withMic={dictation === "key"}
                  listening={listening}
                  onKey={props.onKey}
                  onSpace={props.onSpace}
                  onDelete={props.onDelete}
                  onClear={props.onClear}
                  onMic={props.onMic}
                />
              </View>
              <Dictation label={labels.dictation} />
            </FocusGroup>
          </Rise>
          <FocusGroup focusKey="search:results" style={styles.results}>
            <Content {...props} />
          </FocusGroup>
        </RiseGroup>
      </PageBody>
      <NavRail {...nav} />
    </View>
  );
});

const styles = StyleSheet.create({
  root: { flex: 1 },
  input: { position: "absolute", left: INPUT_LEFT, top: SEARCH_TOP },
    // iOS pose un texte un point plus bas que l'artefact, à position égale.
  keyboard: { marginTop: 26, marginBottom: 27 },
  dictation: { flexDirection: "row", alignItems: "center", gap: 12 },
  dictationText: { ...fonts.text[500], fontSize: 23, lineHeight: 32 },
  results: { position: "absolute", left: RESULTS_LEFT - RESULTS_CLIP, right: RESULTS_RIGHT, top: 0, bottom: 0, overflow: "hidden" },
});
