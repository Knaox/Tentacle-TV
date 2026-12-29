/**
 * Octave mobile — la RECHERCHE : pendant la frappe, ce qu'elle propose ; validée, tout (le meilleur en tête) ou une seule sorte ; vide,
 * ce qu'on a cherché, vu, écouté, et les ambiances. La bibliothèque et l'extension se répondent dans la même page. Un lien partagé
 * se lit : on cherche son titre, jamais le lien. Sans réseau, on cherche dans la musique gardée.
 */
import { useCallback, useEffect, useMemo, useState, type ReactNode } from "react";
import { Keyboard, StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useKindResults, useOctaveSearchHistory, useOctaveSuggestions, useRevealedResults, useSharedLinkSearch } from "@tentacle-tv/api-client";
import { isEmptyLayout, layoutSearch, recentQueriesOf } from "@tentacle-tv/shared/octave";
import { SearchField, Txt, useKitSize } from "@/kit";
import { setShell, shellState, useShell } from "@/kit/shell/shellStore";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { useOctavePageScroll } from "../../layout/useOctavePageScroll";
import { AlbumWarmupProvider, useAlbumWarmupPage } from "../env/albumWarmupScope";
import { useMobileArtworkPreloader } from "../env/artworkPreload";
import { useOwnedLists } from "../env/owned";
import { useDeviceStore, useOctavePagesProvider } from "../env/pagesEnv";
import { MusicHead } from "../ui/MusicHead";
import { MusicPage, MusicScroll, usePageRoom } from "../ui/MusicPage";
import { EmptyState, TrackRowsSkeleton } from "../ui/ViewStates";
import { FilterChips } from "./FilterChips";
import { MoodResults } from "./MoodResults";
import { OfflineSearchResults } from "./OfflineSearchResults";
import { SearchAllView } from "./SearchAllView";
import { SearchHome } from "./SearchHome";
import { SearchKindList } from "./SearchKindList";
import { SuggestionList } from "./SuggestionList";
import { useSearchRoute } from "./useSearchRoute";

const setDraft = (text: string) => setShell({ musicQuery: text });

export function OctaveSearchScreen() {
  const { t, i18n } = useTranslation("music");
  const provider = useOctavePagesProvider();
  const store = useDeviceStore();
  const preloadArtwork = useMobileArtworkPreloader();
  const offline = useOfflineMode();
  const { query, filter, submit: route, clear: clearRoute, setFilter } = useSearchRoute();
  const warm = useAlbumWarmupPage();
  const page = useOctavePageScroll(warm.motion);
  // Au téléphone, le champ est dans la barre ; sur tablette, en tête de la page. Un seul texte pour les deux.
  const { pad } = useKitSize();
  const draft = useShell((s) => s.musicQuery);
  const [typing, setTyping] = useState(false);
  // Une recherche validée ailleurs (retour arrière, lien) reprend le champ.
  useEffect(() => setDraft(query), [query]);
  // L'historique : celui du compte quand le serveur le garde (le même que le bureau), sinon celui de l'appareil.
  const history = useOctaveSearchHistory(store);
  const recents = useMemo(() => recentQueriesOf(history.history), [history.history]);
  const { rememberQuery: remember, forgetQuery: forget } = history;
  const { suggestions } = useOctaveSuggestions(provider, typing ? draft : "", recents);
  const go = useCallback((text: string) => {
    setTyping(false);
    setDraft(text);
    route(text);
  }, [route]);
  const shared = useSharedLinkSearch({ query, draft, go, remember });
  const results = useRevealedResults(provider, shared.isLink ? "" : query, { language: i18n.language, externalDefault: t("search.externalDefault"), preloadArtwork });
  const owned = useOwnedLists(results.external);
  const data = results.library?.data ?? null;
  const shown = results.library?.query ?? "";
  const layout = useMemo(() => layoutSearch(data, owned.lists), [data, owned.lists]);
  const kind = useKindResults(provider, shown, filter, results.external, preloadArtwork);
  const ownedKind = useOwnedLists(kind.lists);

  const submit = useCallback((text: string) => {
    Keyboard.dismiss();
    remember(text);
    go(text);
  }, [go, remember]);
  /** On tape : la page propose. Le champ vidé rend l'accueil de la recherche. */
  const typed = useCallback((text: string) => {
    setTyping(true);
    if (text === "" && query) clearRoute();
  }, [clearRoute, query]);
  const change = useCallback((text: string) => { setDraft(text); typed(text); }, [typed]);
  const send = useCallback(() => { const text = shellState().musicQuery.trim(); if (text) submit(text); }, [submit]);
  useEffect(() => { setShell({ musicField: { onText: typed, onSubmit: send } }); }, [typed, send]);
  useEffect(() => () => setShell({ musicField: null, musicQuery: "" }), []);

  const wanted = draft.trim();
  const suggesting = typing && wanted !== "" && draft !== query;
  const nothing = !!results.library && isEmptyLayout(layout) && !results.externalPending && (results.external?.complete ?? true);
  const preparing = (!offline && results.preparing) || shared.pending;
  // Sur tablette, il flotte au-dessus de ce qui défile, à sa place quoi que montre la page : il garde le clavier d'une vue à l'autre.
  const room = usePageRoom(true);
  const head = (
    <View style={[st.head, pad && st.under]}>
      {!suggesting && !shared.isLink && !offline && !nothing && results.library ? <FilterChips value={filter} onChange={setFilter} /> : null}
    </View>
  );
  const list = !suggesting && !shared.isLink && !offline && query.trim() !== "" && filter !== "all" && results.library;
  let body: ReactNode;
  if (suggesting) body = <SuggestionList suggestions={suggestions} onPick={submit} onFill={change} onForget={forget} />;
  else if (shared.isLink) body = <Txt tone="ink2" accessibilityLiveRegion="polite">{t(shared.failed ? "search.sharedLinkFailed" : "search.sharedLinkReading")}</Txt>;
  else if (!query.trim()) body = <SearchHome recents={recents} history={history} onSearch={submit} />;
  else if (offline) body = <OfflineSearchResults query={query} />;
  else {
    body = (
      <>
        {!results.library ? <TrackRowsSkeleton /> : nothing ? <EmptyState icon="magnifying_glass_minus-regular" title={t("search.nothingFound", { query: shown })} hint={t("search.nothingFoundHint")} />
          : <SearchAllView query={shown} layout={layout} albumOwnership={owned.albumOwnership} externalPending={results.externalPending} onFilter={setFilter} />}
        <MoodResults query={query} />
      </>
    );
  }
  return (
    <AlbumWarmupProvider scope={warm.scope}>
      <MusicPage>
        {list ? (
          <SearchKindList page={page} query={shown} filter={filter} library={data} external={ownedKind.lists} albumOwnership={ownedKind.albumOwnership} pending={kind.pending || results.externalPending} header={head} />
        ) : <MusicScroll page={page} root>{head}{body}</MusicScroll>}
        <MusicHead page={page} title="" />
        {pad ? (
          <View pointerEvents="box-none" style={[st.field, { top: room.paddingTop, left: room.paddingLeft, right: room.paddingRight }]}>
            <SearchField
              value={draft} onChange={change} onSubmitEditing={send} placeholder={t("search.placeholder")} clearLabel={t("search.clear")}
              autoCapitalize="none" accessibilityState={{ busy: preparing }} style={st.wide}
            />
          </View>
        ) : null}
      </MusicPage>
    </AlbumWarmupProvider>
  );
}

const st = StyleSheet.create({
  head: { marginBottom: 14 },
  // La place du champ de la page, puis celle des puces.
  under: { paddingTop: 56 + 14 },
  field: { position: "absolute", zIndex: 21 },
  wide: { maxWidth: 720 },
});
