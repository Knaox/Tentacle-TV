import { useCallback, useEffect, useMemo, useRef, useState } from "react";
import { ActivityIndicator, BackHandler, Keyboard, Pressable, ScrollView, StyleSheet, Text, TextInput, View } from "react-native";
import { useLocalSearchParams, useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useSafeAreaInsets } from "react-native-safe-area-context";
import { Feather } from "@expo/vector-icons";
import { useSearchEpisodes, useTentacleSearch } from "@tentacle-tv/api-client";
import type { SearchPersonHit } from "@tentacle-tv/shared";
import { backOrHome } from "@/utils/backOrHome";
import { SubtleBackground, GlassSurface } from "@/components/ui";
import { CardSheetScope } from "@/components/cards/sheet/CardSheetScope";
import { SeriesGapsScope } from "@/components/seasons/SeriesGapsScope";
import type { CardSheetNavigation } from "@/components/cards/sheet/cardSheetContext";
import { AcceptCompletion, AssistedInput } from "@/components/search/GhostCompletion";
import { QuerySuggestions } from "@/components/search/QuerySuggestions";
import { SearchBrowse, type BrowseTarget } from "@/components/search/SearchBrowse";
import { SearchFilters, availableFilters, type SearchFilter } from "@/components/search/SearchFilters";
import { SearchHome } from "@/components/search/SearchHome";
import { SearchResults, type SearchActions } from "@/components/search/SearchResults";
import { useMobileExternalSearch } from "@/components/search/useMobileExternalSearch";
import { useRecentSearches } from "@/components/search/useRecentSearches";
import { useSearchNavigation } from "@/components/search/useSearchNavigation";
import { ProblemState } from "@/components/problems/ProblemState";
import { usePageProblem } from "@/components/problems/usePageProblem";
import { completionFor, suggestionsFrom } from "@/components/search/searchSuggestionModel";
import { useShellSearch } from "@/kit/shell/useShellSearch";
import { setShell } from "@/kit/shell/shellStore";
import { spacing, typography, FONT_FAMILY, RADIUS, useTheme, useThemedStyles, type AppTheme } from "@/theme";

/** Le serveur répond en quelques millisecondes : on attend juste la fin d'une rafale de frappe. */
const DEBOUNCE_MS = 110;
const setShellQuery = (query: string) => setShell({ query });

/**
 * La recherche Tentacle, sur le moteur du serveur — celle du bureau 1.22.0 :
 * des résultats à chaque lettre, les fautes corrigées, les personnes, genres
 * et studios, le meilleur résultat qui se lance d'un geste, les épisodes, et
 * ce que les extensions trouvent hors de la bibliothèque. Avant la première
 * lettre : l'historique, « Reprendre » et les genres. Filtres en pastilles ;
 * une personne, un genre ou un studio se parcourt sans quitter la recherche.
 *
 * Le clavier se range dès qu'on fait défiler ; `?q=` ouvre la recherche déjà
 * remplie (« chercher dans tout Tentacle » depuis une bibliothèque). Une fiche s'ouvre PAR-DESSUS :
 * le retour ramène aux résultats.
 */
export function SearchScreen() {
  const { t } = useTranslation("search");
  const { colors } = useTheme();
  const st = useThemedStyles(makeStyles);
  const insets = useSafeAreaInsets();
  const router = useRouter();
  const params = useLocalSearchParams<{ q?: string; person?: string; name?: string; tag?: string }>();
  const inputRef = useRef<TextInput>(null);
  // Sur téléphone, le champ est la loupe de la barre : la page lit son texte et n'en dessine pas d'autre.
  const bar = useShellSearch();
  const inBar = bar.active;
  const [ownQuery, setOwnQuery] = useState(typeof params.q === "string" ? params.q : "");
  const query = inBar ? bar.text : ownQuery;
  const setQuery = inBar ? bar.setText : setOwnQuery;
  const { q: asked } = params;
  useEffect(() => { if (inBar && typeof asked === "string") setShellQuery(asked); }, [inBar, asked]);
  const [debounced, setDebounced] = useState(query.trim());
  const [filter, setFilter] = useState<SearchFilter>("all");
  // `?person=` ouvre directement une filmographie (un acteur touché sur une fiche).
  const [browse, setBrowse] = useState<BrowseTarget | null>(() => personFromParams(params));
  // Ouverte sur une filmographie : « Retour » ramène à la fiche, pas à une recherche vide.
  const openedOnPerson = useRef(browse !== null);
  const [focused, setFocused] = useState(false);
  const recents = useRecentSearches();
  const nav = useSearchNavigation({ modal: false });

  useEffect(() => {
    const timer = setTimeout(() => setDebounced(query.trim()), DEBOUNCE_MS);
    return () => clearTimeout(timer);
  }, [query]);
  useEffect(() => {
    // Une filmographie ouverte d'une fiche se lit : pas de clavier par-dessus.
    if (openedOnPerson.current) return;
    const timer = setTimeout(() => inputRef.current?.focus(), 120);
    return () => clearTimeout(timer);
  }, []);

  const searching = debounced.length > 0 && browse === null;
  const search = useTentacleSearch(debounced, { limit: filter === "all" ? 10 : 48, enabled: searching });
  // Une recherche en échec n'est pas « aucun résultat » : le dire, et réessayer.
  const failure = usePageProblem(search.data ? null : search.error, {
    target: "tentacle", availability: { canGoBack: false }, onRetry: () => void search.refetch(),
  });
  const episodes = useSearchEpisodes(debounced, { limit: filter === "episodes" ? 30 : 8, enabled: searching });
  const external = useMobileExternalSearch(debounced, { limit: 10, enabled: searching });
  const episodeList = useMemo(() => episodes.data?.episodes ?? [], [episodes.data]);
  const filters = useMemo(() => availableFilters(search.data, episodeList.length), [search.data, episodeList.length]);
  // Les requêtes complètes et la suite grise du meilleur titre — la
  // correction, elle, se dit déjà en tête des résultats.
  const suggestions = useMemo(
    () => suggestionsFrom(debounced, search.data, { correction: false }),
    [debounced, search.data],
  );
  const completion = searching && focused ? completionFor(query, suggestions) : null;
  // Les séries trouvées : celles qui sont incomplètes offrent leurs saisons à demander.
  const seriesFound = useMemo(() => {
    const top = search.data?.top;
    return [...(top?.kind === "item" ? [top.hit.item] : []), ...(search.data?.series ?? []).map((hit) => hit.item)];
  }, [search.data]);

  // Un filtre qui n'a plus rien à montrer (nouvelle requête) retombe sur « Tout ».
  useEffect(() => {
    if (filter !== "all" && !filters.some((f) => f.key === filter)) setFilter("all");
  }, [filters, filter]);

  // Retour matériel (Android) : il sort d'abord du parcours.
  useEffect(() => {
    if (browse === null) return;
    const sub = BackHandler.addEventListener("hardwareBackPress", () => { setBrowse(null); return true; });
    return () => sub.remove();
  }, [browse]);

  // Ouvrir un résultat, c'est retenir la requête qui y a mené — la requête
  // COURANTE, lue par une référence : des actions qui dépendraient de la
  // frappe changeraient à chaque lettre, et tous les résultats mémoïsés
  // (cartes comprises) se re-rendraient avec elles.
  const { push: pushRecent } = recents;
  const queryRef = useRef(query);
  useEffect(() => { queryRef.current = query; }, [query]);
  const remember = useCallback(() => pushRecent(queryRef.current), [pushRecent]);
  const actions = useMemo<SearchActions>(() => ({
    openItem: (id) => { remember(); nav.openItem(id); },
    playItem: (id) => { remember(); nav.playItem(id); },
    openPerson: (person: SearchPersonHit) => { remember(); setBrowse({ kind: "person", id: person.id, person }); },
    openFacet: (kind, name) => { remember(); setBrowse({ kind, name }); },
    openExternalItem: (provider, item) => { remember(); nav.openExternalItem(provider, item); },
    openExternal: (provider, href) => { remember(); nav.openExternal(provider, href); },
  }), [remember, nav]);

  // La feuille d'appui long des résultats : Lire et Plus d'infos referment
  // d'abord la recherche (modale), et retiennent la requête qui y a mené.
  const sheetNavigation = useMemo<CardSheetNavigation>(
    () => ({ play: actions.playItem, open: actions.openItem }),
    [actions],
  );

  const pick = useCallback((value: string) => {
    setQuery(value);
    setDebounced(value.trim());
    setFilter("all");
    setBrowse(null);
  }, [setQuery]);
  // Taper dans la barre quitte ce qu'on parcourait, comme taper dans le champ de la page.
  const typed = useRef(query);
  useEffect(() => {
    if (!inBar || typed.current === query) return;
    typed.current = query;
    openedOnPerson.current = false;
    setBrowse(null);
  }, [inBar, query]);

  const headerTop = Math.max(insets.top, 24) + spacing.md;

  return (
    <SeriesGapsScope items={seriesFound}>
    <CardSheetScope navigation={sheetNavigation}>
      <SubtleBackground ambient>
        <View style={[inBar ? null : st.headerWrap, { paddingTop: headerTop }]}>
          {inBar ? null : <GlassSurface intensity={28} radius={0} bordered={false} style={StyleSheet.absoluteFillObject} />}
          {inBar ? null : <View style={st.headerRow}>
            <View style={st.searchWrap}>
              <Feather name="search" size={16} color={colors.text.tertiary} />
              <AssistedInput
                ref={inputRef}
                value={query}
                completion={completion}
                textStyle={st.inputText}
                onChangeText={(value) => { openedOnPerson.current = false; setQuery(value); setBrowse(null); }}
                onSubmitEditing={() => pushRecent(query)}
                onFocus={() => setFocused(true)}
                onBlur={() => setFocused(false)}
                placeholder={t("placeholder")}
                placeholderTextColor={colors.text.quaternary}
                autoCapitalize="none"
                autoCorrect={false}
                accessibilityLabel={t("dialog")}
                returnKeyType="search"
              />
              {completion !== null && <AcceptCompletion onAccept={() => setQuery(query + completion)} />}
              {search.isFetching && searching && <ActivityIndicator size="small" color={colors.text.tertiary} />}
              {query.length > 0 && (
                <Pressable onPress={() => pick("")} hitSlop={10} accessibilityRole="button" accessibilityLabel={t("clear")} style={st.clearBtn}>
                  <Feather name="x" size={14} color={colors.text.tertiary} />
                </Pressable>
              )}
            </View>
            <Pressable onPress={() => backOrHome(router)} hitSlop={10} accessibilityRole="button" accessibilityLabel={t("cancel")} style={st.cancelBtn}>
              <Text style={st.cancelTxt}>{t("cancel")}</Text>
            </Pressable>
          </View>}
          {searching && <SearchFilters options={filters} active={filter} onChange={setFilter} />}
        </View>

        <ScrollView
          keyboardDismissMode="on-drag"
          keyboardShouldPersistTaps="handled"
          contentContainerStyle={{ paddingBottom: insets.bottom + 48 }}
        >
          {browse !== null ? (
            <SearchBrowse
              target={browse}
              onBack={() => (openedOnPerson.current ? backOrHome(router) : setBrowse(null))}
              onOpen={actions.openItem}
              onOpenExternal={actions.openExternalItem}
              onSeeAllExternal={actions.openExternal}
            />
          ) : debounced.length === 0 ? (
            <SearchHome
              recent={recents.recent}
              onPick={pick}
              onRemove={recents.remove}
              onClear={recents.clear}
              onGenre={(name) => setBrowse({ kind: "genre", name })}
              onOpen={nav.openItem}
            />
          ) : (
            <>
              {filter === "all" && (
                <QuerySuggestions
                  queries={suggestions.queries}
                  onPick={(value) => { pick(value); Keyboard.dismiss(); }}
                  layout="rail"
                />
              )}
              {failure.model ? (
                <ProblemState embedded model={failure.model} onAction={failure.onAction} busy={search.isRefetching ? "retry" : null} />
              ) : <SearchResults
                query={debounced}
                response={search.data}
                episodes={episodeList}
                external={external}
                filter={filter}
                onFilter={setFilter}
                onRetry={pick}
                actions={actions}
              />}
            </>
          )}
        </ScrollView>
      </SubtleBackground>
    </CardSheetScope>
    </SeriesGapsScope>
  );
}

function personFromParams(params: { person?: string; name?: string; tag?: string }): BrowseTarget | null {
  if (typeof params.person !== "string" || params.person === "") return null;
  const name = typeof params.name === "string" ? params.name : "";
  const imageTag = typeof params.tag === "string" && params.tag !== "" ? params.tag : null;
  return { kind: "person", id: params.person, person: { id: params.person, name, imageTag, roles: [], count: 0, score: 0 } };
}

const makeStyles = (t: AppTheme) => StyleSheet.create({
  headerWrap: { paddingBottom: spacing.md, borderBottomWidth: StyleSheet.hairlineWidth, borderBottomColor: t.colors.border.subtle },
  headerRow: { flexDirection: "row" as const, alignItems: "center" as const, gap: spacing.sm, paddingHorizontal: spacing.screenPadding, width: "100%" as const, maxWidth: 860, alignSelf: "center" as const },
  searchWrap: {
    flex: 1, flexDirection: "row" as const, alignItems: "center" as const, gap: spacing.sm,
    backgroundColor: t.colors.fill.soft, borderWidth: 1, borderColor: t.colors.border.subtle,
    borderRadius: RADIUS.lg, paddingHorizontal: spacing.md, height: 46,
  },
  inputText: { ...typography.body, fontFamily: FONT_FAMILY.regular, color: t.colors.text.primary, letterSpacing: -0.1 },
  clearBtn: {
    width: 22, height: 22, borderRadius: 11,
    backgroundColor: t.colors.fill.medium,
    alignItems: "center" as const, justifyContent: "center" as const,
  },
  cancelBtn: { paddingHorizontal: 4, paddingVertical: 8 },
  cancelTxt: { ...typography.body, fontFamily: FONT_FAMILY.semibold, color: t.colors.brand.light, letterSpacing: 0.1 },
});
