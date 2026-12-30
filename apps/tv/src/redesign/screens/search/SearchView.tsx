import { memo } from "react";
import { StyleSheet, Text, View } from "react-native";
import { LiveAmbientBackdrop } from "../../background/AmbientBackdrop";
import type { AmbientSource } from "../../background/ambientSource";
import type { CardModel } from "../../cards/cardTypes";
import type { ArtworkPalette } from "../../color/artworkPalette";
import { FocusGroup } from "../../focus/FocusGroup";
import { Icon } from "../../icons/Icon";
import { NavRail, type NavRailProps } from "../../nav/NavRail";
import { useSkin } from "../../skin/SkinProvider";
import { text } from "../../theme/tokens";
import { SearchDiscover } from "./SearchDiscover";
import { SearchField } from "./SearchField";
import { SearchKeyboard } from "./SearchKeyboard";
import { SearchLoading } from "./SearchLoading";
import { SearchResults } from "./SearchResults";
import { SearchSuggestions } from "./SearchSuggestions";
import {
  INPUT_LEFT,
  KEYBOARD_WIDTH,
  RESULTS_CLIP,
  RESULTS_LEFT,
  SEARCH_TOP,
  type SearchContentModel,
  type SearchFacetModel,
  type SearchInputLabels,
  type SearchPersonModel,
  type SearchSuggestionModel,
} from "./searchViewModel";

/**
 * La recherche (« Mue TV », `.split`) : à gauche la saisie — la requête en
 * grandes lettres, le clavier en grille, les suggestions ; à droite les
 * résultats en rangées, qui bordent l'écran. La navigation flotte à gauche
 * (« Rechercher » actif), le fond prend la lumière du meilleur résultat ou de
 * la carte focalisée.
 *
 * Contrat — tout arrive résolu, la vue ne fait que dessiner et rappeler :
 * - `query`, `completion`, `suggestions` : la saisie de l'écran, débattue
 *   (150 ms) ; `useTentacleSearch(debounced)` + `suggestionsFrom` /
 *   `completionFor` / `inlineCompletion` (shared) — cinq au plus ;
 * - `content` : `idle` (rien de tapé : `readRecentSearches` et
 *   `useSearchDiscover().genres`), `loading` (première réponse attendue),
 *   `results` (`tvSearchSections(useTentacleSearch().data,
 *   useSearchEpisodes().episodes)` et `tvSearchNotice`, tv-core ; `stale`
 *   quand `foldForSearch(data.query) !== foldForSearch(debounced)`), `empty`
 *   (`tvSearchIsEmpty`) ; cartes par `resolveCardMarkers`, lignes par
 *   `itemMeta` / `matchReason` / `personMeta` ;
 * - `dictation` : `system` sur tvOS (le champ ouvre le clavier système, sa
 *   dictée ; aucun micro), `systemAndKey` sur Android TV (le champ ouvre le
 *   clavier système — Gboard, Leanback, et leur dictée — ET la touche micro
 *   de l'app, `useSpeechRecognition`),
 *   `key` : la touche micro seule, le champ n'est qu'un affichage ;
 * - `palette` : `paletteFromBlurHash` du meilleur résultat ; `ambient` :
 *   celle de la carte focalisée, que le fond suit seul.
 * Callbacks : la saisie (`onKey`, `onSpace`, `onDelete`, `onClear`,
 * `onMic`, `onPressField`), le choix d'une suggestion ou d'une recherche
 * récente (remplace la saisie), l'ouverture d'un résultat — la
 * mémorisation (`pushRecentSearch`) et la navigation restent à l'écran.
 *
 * Clés de groupe : `search:input` (champ, clavier, suggestions) et
 * `search:results` (la colonne de droite) — chacune peut garder le dernier
 * élément visité, pour qu'aller et venir de l'une à l'autre ne perde pas sa
 * place.
 */

export interface SearchViewProps {
  nav: NavRailProps;
  query: string;
  completion: string | null;
  suggestions: SearchSuggestionModel[];
  content: SearchContentModel;
  labels: SearchInputLabels;
  dictation: "system" | "key" | "systemAndKey";
  /** Android TV : le micro écoute. */
  listening?: boolean;
  palette: ArtworkPalette;
  /** La lumière de la carte focalisée, que le fond suit seul (`ambientSource`). */
  ambient?: AmbientSource;
  onPressField?: () => void;
  onKey?: (char: string) => void;
  onSpace?: () => void;
  onDelete?: () => void;
  onClear?: () => void;
  onMic?: () => void;
  onPickSuggestion?: (query: string) => void;
  onPickRecent?: (query: string) => void;
  onPickGenre?: (name: string) => void;
  onOpenTop?: () => void;
  onFocusTop?: (focused: boolean) => void;
  onPressCard?: (sectionKey: string, card: CardModel) => void;
  onLongPressCard?: (sectionKey: string, card: CardModel) => void;
  onFocusCard?: (sectionKey: string, card: CardModel) => void;
  onOpenPerson?: (person: SearchPersonModel) => void;
  onOpenFacet?: (facet: SearchFacetModel) => void;
}

/** Où est la dictée : une ligne sous le clavier, jamais focalisable. */
function DictationHint({ label }: { label: string }) {
  const { ink3 } = useSkin();
  return (
    <View style={styles.hint}>
      <Icon name="mic" size={26} color={ink3} />
      <Text style={[text.small, styles.hintText, { color: ink3 }]} numberOfLines={2}>{label}</Text>
    </View>
  );
}

export const SearchView = memo(function SearchView(props: SearchViewProps) {
  const { nav, query, completion, suggestions, content, labels, dictation, listening, palette, ambient } = props;
  const { bg } = useSkin();
  return (
    <View style={[styles.root, { backgroundColor: bg }]}>
      <LiveAmbientBackdrop source={ambient} palette={palette} />
      <FocusGroup focusKey="search:input" style={styles.input}>
        <SearchField
          query={query}
          completion={completion}
          placeholder={labels.placeholder}
          systemInput={dictation !== "key"}
          onPress={props.onPressField}
        />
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
        {/* Les suggestions prennent la place du rappel de la dictée : le clavier, lui, ne bouge pas. */}
        {suggestions.length > 0 ? (
          <SearchSuggestions typed={query} suggestions={suggestions} onPick={props.onPickSuggestion} />
        ) : dictation !== "key" ? (
          <DictationHint label={labels.dictationHint} />
        ) : null}
      </FocusGroup>
      <FocusGroup focusKey="search:results" style={styles.results}>
        {content.kind === "results" ? (
          <SearchResults
            notice={content.notice}
            stale={content.stale}
            sections={content.sections}
            onOpenTop={props.onOpenTop}
            onFocusTop={props.onFocusTop}
            onPressCard={props.onPressCard}
            onLongPressCard={props.onLongPressCard}
            onFocusCard={props.onFocusCard}
            onOpenPerson={props.onOpenPerson}
            onOpenFacet={props.onOpenFacet}
          />
        ) : content.kind === "loading" ? (
          <SearchLoading label={content.label} />
        ) : (
          <SearchDiscover
            discover={content.discover}
            empty={content.kind === "empty"}
            onPickRecent={props.onPickRecent}
            onPickGenre={props.onPickGenre}
          />
        )}
      </FocusGroup>
      <NavRail {...nav} />
    </View>
  );
});

const styles = StyleSheet.create({
  root: { flex: 1 },
  input: { position: "absolute", left: INPUT_LEFT, top: SEARCH_TOP, width: KEYBOARD_WIDTH },
  keyboard: { marginTop: 26, marginBottom: 22 },
  hint: { flexDirection: "row", alignItems: "center", gap: 12, marginTop: 6 },
  hintText: { flexShrink: 1 },
  // Rognée un peu avant sa première carte : une rangée qui défile ne passe
  // jamais sous le clavier.
  results: { position: "absolute", left: RESULTS_LEFT - RESULTS_CLIP, top: 0, right: 0, bottom: 0, overflow: "hidden" },
});
