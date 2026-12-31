/**
 * Octave mobile — la RECHERCHE : pendant la frappe, ce qu'elle propose ; validée, tout (le meilleur en tête) ou une seule sorte ; vide,
 * ce qu'on a cherché, vu, écouté, et les ambiances. La bibliothèque et l'extension se répondent dans la même page, tenue par le
 * moteur (`searchPage.ts`). Un lien partagé se lit : on cherche son titre, jamais le lien. Sans réseau, on cherche dans la musique gardée.
 */
import { useCallback, useEffect, useState, type ReactNode } from "react";
import { Keyboard, StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { SearchField, Txt, useKitSize } from "@/kit";
import { setShell, shellState, useShell } from "@/kit/shell/shellStore";
import { useOfflineMode } from "@/offline/useOfflineMode";
import { useOctavePageScroll } from "../../layout/useOctavePageScroll";
import { AlbumWarmupProvider, useAlbumWarmupPage } from "../env/albumWarmupScope";
import { MusicHead } from "../ui/MusicHead";
import { MusicPage, MusicScroll, usePageRoom } from "../ui/MusicPage";
import { EmptyState, TrackRowsSkeleton } from "../ui/ViewStates";
import { FilterChips } from "./FilterChips";
import { MoodResults } from "./MoodResults";
import { OfflineSearchResults } from "./OfflineSearchResults";
import { SearchAllView } from "./SearchAllView";
import "./searchArtwork";
import { SearchHome } from "./SearchHome";
import { useSearchHistory } from "./searchHistory";
import { SearchKindList } from "./SearchKindList";
import { useSearchPage } from "./searchPage";
import { SuggestionList } from "./SuggestionList";
import { useSearchRoute } from "./useSearchRoute";
import { useSuggestions } from "./useSuggestions";

const setDraft = (text: string) => setShell({ musicQuery: text });

export function OctaveSearchScreen() {
  const { t } = useTranslation("music");
  const offline = useOfflineMode();
  const { query, filter, submit: route, clear: clearRoute, setFilter } = useSearchRoute();
  const warm = useAlbumWarmupPage();
  const scroll = useOctavePageScroll(warm.motion);
  // Au téléphone, le champ est dans la barre ; sur tablette, en tête de la page. Un seul texte pour les deux.
  const { pad } = useKitSize();
  const draft = useShell((s) => s.musicQuery);
  const [typing, setTyping] = useState(false);
  // Une recherche validée ailleurs (retour arrière, lien) reprend le champ.
  useEffect(() => setDraft(query), [query]);
  // Une recherche oubliée quitte aussi ce que la frappe propose.
  const [turn, setTurn] = useState(0);
  const history = useSearchHistory(useCallback(() => setTurn((was) => was + 1), []));
  const { remember, forgetQuery: forget } = history;
  const { suggestions, link: pasted } = useSuggestions(typing ? draft : "", turn);
  const go = useCallback((text: string) => {
    setTyping(false);
    setDraft(text);
    route(text);
  }, [route]);
  // Sans réseau, seul un lien partagé se lit encore (son texte dit le titre).
  const { shown: page, asked, preparing: waiting } = useSearchPage(offline && !query.includes("://") ? "" : query.trim(), filter);
  const link = asked?.link ?? null;
  const named = asked?.named ?? null;
  // Un lien de titre collé se valide de lui-même ; le titre qu'il nomme prend sa place dans l'adresse.
  useEffect(() => { if (pasted && draft !== query) go(draft.trim()); }, [draft, go, pasted, query]);
  useEffect(() => { if (named) go(named); }, [go, named]);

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
  const preparing = !offline && waiting && link !== "failed";
  // Sur tablette, il flotte au-dessus de ce qui défile, à sa place quoi que montre la page : il garde le clavier d'une vue à l'autre.
  const room = usePageRoom(true);
  const results = !suggesting && link === null && !offline && page;
  const head = (
    <View style={[st.head, pad && st.under]}>
      {results && !results.empty ? <FilterChips value={filter} onChange={setFilter} /> : null}
    </View>
  );
  let body: ReactNode;
  if (suggesting) body = <SuggestionList suggestions={suggestions} onPick={submit} onFill={change} onForget={forget} />;
  else if (link !== null) body = <Txt tone="ink2" accessibilityLiveRegion="polite">{t(link === "failed" ? "search.sharedLinkFailed" : "search.sharedLinkReading")}</Txt>;
  else if (!query.trim()) body = <SearchHome history={history} onSearch={submit} />;
  else if (offline) body = <OfflineSearchResults query={query} />;
  else {
    body = (
      <>
        {!page ? <TrackRowsSkeleton /> : page.empty ? <EmptyState icon="magnifying_glass_minus-regular" title={t("search.nothingFound", { query: page.q })} hint={t("search.nothingFoundHint")} />
          : <SearchAllView page={page} onFilter={setFilter} />}
        <MoodResults moods={asked?.moods ?? []} />
      </>
    );
  }
  return (
    <AlbumWarmupProvider scope={warm.scope}>
      <MusicPage>
        {results && results.filter !== "all" ? <SearchKindList scroll={scroll} page={results} header={head} /> : <MusicScroll page={scroll} root>{head}{body}</MusicScroll>}
        <MusicHead page={scroll} title="" />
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
