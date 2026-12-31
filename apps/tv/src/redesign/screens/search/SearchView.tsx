import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import type { CardModel } from "../../cards/cardTypes";
import { FocusGroup } from "../../focus/FocusGroup";
import { Icon } from "../../icons/Icon";
import { PageBody } from "../../motion/PageBody";
import { Rise, RiseGroup } from "../../motion/rise";
import { NavRail, type NavRailProps } from "../../nav/NavRail";
import { useSkin } from "../../skin/SkinProvider";
import { fonts } from "../../theme/tokens";
import type { QuerySource } from "./querySource";
import { SearchEmpty } from "./SearchEmpty";
import { SearchField } from "./SearchField";
import { SearchKeyboard } from "./SearchKeyboard";
import { SearchLoading } from "./SearchLoading";
import { SearchRest } from "./SearchRest";
import { SearchResults } from "./SearchResults";
import {
  INPUT_LEFT,
  KEYBOARD_WIDTH,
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
 * un résultat, lui, paraît d'un coup. Le fond reste à Tentacle, un aplat du
 * thème : la couleur d'un film est celle de sa ligne, et les affiches y peignent
 * leurs coins au lieu de se rogner.
 *
 * Contrat, tout arrive résolu, la vue ne fait que dessiner et rappeler :
 * - `content` : `idle` (rien de tapé), `results` (`searchPageSections`),
 *   `empty` (rien ne répond), `loading` (la première réponse tarde) ;
 * - `dictation` : `system` (le système dicte), `systemAndKey` et `key` (Android
 *   TV : l'app écoute, sa touche micro s'ajoute au clavier) ; `dictationNote` :
 *   ce que la ligne du micro dit à la place du geste, `null` pour la retirer ;
 * - la mémorisation (`pushRecentSearch`) et la navigation restent à l'écran.
 *
 * Clés de groupe : `search:input` (champ, clavier) et `search:results` (la
 * colonne de droite) : chacune garde le dernier élément visité, pour qu'aller et
 * venir de l'une à l'autre ne perde pas sa place.
 */

export interface SearchViewProps {
  nav: NavRailProps;
  query: string | QuerySource;
  content: SearchContentModel;
  labels: SearchInputLabels;
  dictation: "system" | "key" | "systemAndKey";
  dictationNote?: string | null;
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

/** Par où dicter : le micro et son geste sous le clavier, jamais focalisables. `live` : ce que le micro vit en ce moment. */
const Dictation = memo(function Dictation({ label, live }: { label: string; live: boolean }) {
  const { ink, ink2 } = useSkin();
  const color = live ? ink : ink2;
  return (
    <View style={styles.dictation}>
      <Icon name="mic" size={32} color={color} />
      <Text style={[styles.dictationText, { color }]} numberOfLines={3}>{label}</Text>
    </View>
  );
});

type ContentProps = Pick<
  SearchViewProps,
  "content" | "onPickRecent" | "onPickGenre" | "onOpenTop" | "onLongPressTop" | "onPressCard" | "onLongPressCard" | "onOpenPerson" | "onOpenFacet"
>;

/** La colonne de droite : une frappe qui ne change pas `content` ne la touche pas. */
const Content = memo(function Content(props: ContentProps) {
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
});

export const SearchView = memo(function SearchView(props: SearchViewProps) {
  const { nav, query, labels, dictation, listening } = props;
  const note = props.dictationNote === undefined ? labels.dictation : props.dictationNote;
  const { bg } = useSkin();
  return (
    <View style={[styles.root, { backgroundColor: bg }]}>
      <PageBody pushed={nav.expanded}>
        <RiseGroup>
          <Rise index={0} style={styles.input}>
            <FocusGroup focusKey="search:input">
              <SearchField query={query} placeholder={labels.placeholder} label={labels.field} onPress={props.onPressField} />
              <View style={styles.keyboard}>
                <SearchKeyboard
                  labels={labels}
                  withMic={dictation !== "system"}
                  listening={listening}
                  onKey={props.onKey}
                  onSpace={props.onSpace}
                  onDelete={props.onDelete}
                  onClear={props.onClear}
                  onMic={props.onMic}
                />
              </View>
              {note === null ? null : <Dictation label={note} live={listening === true} />}
            </FocusGroup>
          </Rise>
          <FocusGroup focusKey="search:results" style={styles.results}>
            <Content
              content={props.content}
              onPickRecent={props.onPickRecent}
              onPickGenre={props.onPickGenre}
              onOpenTop={props.onOpenTop}
              onLongPressTop={props.onLongPressTop}
              onPressCard={props.onPressCard}
              onLongPressCard={props.onLongPressCard}
              onOpenPerson={props.onOpenPerson}
              onOpenFacet={props.onOpenFacet}
            />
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
  dictation: { flexDirection: "row", alignItems: "center", gap: 14, width: KEYBOARD_WIDTH },
  dictationText: { ...fonts.text[500], flex: 1, fontSize: 23, lineHeight: 32 },
  results: { position: "absolute", left: RESULTS_LEFT - RESULTS_CLIP, right: RESULTS_RIGHT, top: 0, bottom: 0, overflow: "hidden" },
});
