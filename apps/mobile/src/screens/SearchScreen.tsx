/**
 * LA RECHERCHE. Sur téléphone, le champ est la loupe de la barre : la page lit son texte. Sur tablette, il est dans la page.
 * Des résultats à chaque lettre, composés par le moteur ; avant la première, ce qu'on a cherché et les genres à parcourir.
 *
 * `?q=` l'ouvre remplie, `?genre=` et `?studio=` sur ce qu'on parcourt ; `?person=` mène à la page de la personne.
 */
import { useCallback, useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { BackHandler, Keyboard, StyleSheet, View } from "react-native";
import { Redirect, useLocalSearchParams, type Href } from "expo-router";
import { useTranslation } from "react-i18next";
import { askOrRefuse, useCoreQuery } from "@tentacle-tv/api-client";
import type { SearchScreen as FoundScreen } from "@tentacle-tv/core/generated/SearchScreen";
import type { SearchTab } from "@tentacle-tv/core/generated/SearchTab";
import { PageTrouble } from "@/components/catalog/WallStates";
import { BeyondSections } from "@/components/search/Beyond";
import { SearchBrowse, type Browsed } from "@/components/search/SearchBrowse";
import { SearchFoundView } from "@/components/search/SearchFoundView";
import { SearchIdle } from "@/components/search/SearchIdle";
import { useBeyond } from "@/components/search/useBeyond";
import Animated from "react-native-reanimated";
import { Bone, Chip, Chips, GiantTitle, Gutter, SearchField, SkinProvider, WaitingRail, useKitSize, useLook, useSkin } from "@/kit";
import { PAD_HEAD } from "@/components/catalog/WallScroll";
import { ScreenScroll } from "@/kit/navigation";
import { setShell, useShellSearch } from "@/kit/shell";

/** Le serveur répond en quelques millisecondes : on attend juste la fin d'une rafale de frappe. */
const DEBOUNCE_MS = 110;
const IMAGES = { posterHeight: 450, bannerHeight: 400, logoHeight: 0, quality: 82 };
const TAB: Record<SearchTab, string> = { all: "all", movies: "movies", series: "series", people: "people", collections: "collections", episodes: "episodes" };
const text = (value: string | string[] | undefined) => (typeof value === "string" ? value : "");

export function SearchScreen() {
  const params = useLocalSearchParams<{ q?: string; person?: string; genre?: string; studio?: string }>();
  const person = text(params.person);
  if (person) return <Redirect href={`/person/${person}` as Href} />;
  const genre = text(params.genre);
  const studio = text(params.studio);
  return <Search asked={text(params.q)} arrived={genre ? { kind: "genre", name: genre } : studio ? { kind: "studio", name: studio } : null} />;
}

function Search({ asked, arrived }: { asked: string; arrived: Browsed | null }) {
  const { t, i18n } = useTranslation("search");
  const { pad } = useKitSize();
  const bar = useShellSearch();
  const inBar = bar.active;
  const [own, setOwn] = useState(asked);
  const query = inBar ? bar.text : own;
  const setQuery = inBar ? bar.setText : setOwn;
  useEffect(() => { if (inBar && asked) setShell({ query: asked }); }, [inBar, asked]);

  const [settled, setSettled] = useState(query.trim());
  useEffect(() => {
    const timer = setTimeout(() => setSettled(query.trim()), DEBOUNCE_MS);
    return () => clearTimeout(timer);
  }, [query]);
  const [tab, setTab] = useState<SearchTab>("all");
  const [browsed, setBrowsed] = useState<Browsed | null>(arrived);
  const searching = settled !== "" && browsed === null;

  // Taper quitte ce qu'on parcourait, et revient à « Tout ».
  const typed = useRef(query);
  useEffect(() => {
    if (typed.current === query) return;
    typed.current = query;
    setBrowsed(null);
    setTab("all");
  }, [query]);
  useEffect(() => {
    if (!browsed) return undefined;
    const back = BackHandler.addEventListener("hardwareBackPress", () => { setBrowsed(null); return true; });
    return () => back.remove();
  }, [browsed]);

  const answer = useCoreQuery(searching ? { domain: "library", type: "searchScreen", query: settled, tab, locale: i18n.language, imageSizes: IMAGES } : null);
  // La réponse d'avant reste montrée pendant que la suivante se cherche : la page ne clignote pas à chaque lettre.
  const last = useRef<FoundScreen | undefined>(undefined);
  useEffect(() => { if (answer.data) last.current = answer.data; else if (!searching) last.current = undefined; }, [answer.data, searching]);
  const found = answer.data ?? (searching && answer.status === "loading" ? last.current : undefined);

  const library = useMemo(() => {
    const tiles = [...(answer.data?.top?.tile ? [answer.data.top.tile] : []), ...(answer.data?.sections.flatMap((one) => one.tiles) ?? [])];
    return tiles.map(({ title, year }) => ({ name: title, year }));
  }, [answer.data]);
  const kind = tab === "movies" ? "movie" : tab === "series" ? "series" : undefined;
  const wide = tab === "all" || kind !== undefined;
  const beyond = useBeyond({ query: searching && wide ? settled : "", kind, library, ready: answer.data !== undefined });

  const latest = useRef(query);
  useEffect(() => { latest.current = query; }, [query]);
  const remember = useCallback(() => {
    void askOrRefuse({ domain: "library", type: "recentSearchPush", query: latest.current }).catch(() => undefined);
  }, []);
  const search = useCallback((next: string) => {
    setQuery(next);
    setSettled(next.trim());
    setTab("all");
    setBrowsed(null);
    Keyboard.dismiss();
  }, [setQuery]);
  const facet = useCallback((path: string) => {
    const [name, value] = (path.split("?")[1] ?? "").split("=");
    if (value && (name === "genre" || name === "studio")) setBrowsed({ kind: name, name: decodeURIComponent(value) });
  }, []);

  // La page prend les couleurs de son meilleur résultat.
  const best = searching ? found?.top?.tile : null;
  const face = useLook({ id: best?.id ?? "", pictures: best?.poster ? [best.poster] : [] });
  const tabs = useMemo(() => (found?.tabs ?? []).map(({ tab: key }) => ({ key, label: t(TAB[key] as "all") })), [found?.tabs, t]);

  return (
    <SkinProvider face={face}>
      <ScreenScroll belowHeader>
        <Gutter style={pad ? st.head : undefined}>
          {/* Sur une tablette, le titre reste : le champ ne saute pas sous les doigts à la première lettre. */}
          {(searching && !pad) || browsed ? null : <GiantTitle size="page" max={92} lines={1} style={st.title}>{t("pageTitle")}</GiantTitle>}
          {inBar ? null : (
            <FieldPlate wide={pad}>
              <SearchField
                autoFocus={!arrived} value={query} onChange={setQuery} placeholder={t("placeholder")} clearLabel={t("clear")} returnKeyType="search"
                autoCorrect={false} autoCapitalize="none" onSubmitEditing={remember}
              />
            </FieldPlate>
          )}
          {browsed ? <SearchBrowse browsed={browsed} onBack={() => setBrowsed(null)} /> : !searching ? (
            <SearchIdle onQuery={search} onGenre={(name) => { Keyboard.dismiss(); setBrowsed({ kind: "genre", name }); }} />
          ) : (
            <>
              {tabs.length > 0 ? <View style={st.tabs}><Chips options={tabs} value={tab} onChange={setTab} label={t("dialog")} /></View> : null}
              {tab === "all" && found && !found.empty && found.queries.length > 0 ? (
                <View style={st.queries}>{found.queries.map((one) => <Chip key={one} icon="magnifying_glass-regular" onPress={() => search(one)}>{one}</Chip>)}</View>
              ) : null}
              {found ? (
                <SearchFoundView found={found} tab={tab} elsewhere={beyond.results.length > 0 || beyond.pending} onTab={setTab} onQuery={search} onFacet={facet} onUse={remember} />
              ) : answer.status === "refused" ? <PageTrouble onRetry={() => void answer.reload()} /> : <Waiting />}
              <BeyondSections beyond={beyond} grid={tab !== "all"} />
            </>
          )}
        </Gutter>
      </ScreenScroll>
    </SkinProvider>
  );
}

/** La page avant sa première réponse : le meilleur résultat, puis une rangée. */
/** Sur la page nue, le verre du champ ne se voit pas : il se pose sur une plaque claire. */
function FieldPlate({ wide, children }: { wide: boolean; children: ReactNode }) {
  const { styles } = useSkin();
  return <Animated.View style={[st.field, wide && st.wide, styles.fill.glassSolid]}>{children}</Animated.View>;
}

function Waiting() {
  const { pad } = useKitSize();
  const card = pad ? 150 : 122;
  return (
    <>
      <Bone height={pad ? 216 : 172} radius={24} style={[st.best, pad && st.wide]} />
      <Bone width={120} height={24} radius={8} rank={1} style={st.name} />
      <WaitingRail width={card} height={card * 1.5} />
    </>
  );
}

const st = StyleSheet.create({
  head: { paddingTop: PAD_HEAD },
  title: { marginBottom: 18 },
  field: { marginBottom: 26, borderRadius: 28, borderCurve: "continuous", boxShadow: "0px 8px 24px 0px rgba(20, 12, 36, 0.10)" },
  wide: { maxWidth: 640 },
  tabs: { marginBottom: 14 },
  queries: { flexDirection: "row", flexWrap: "wrap", gap: 8, marginBottom: 16 },
  best: { marginBottom: 34 },
  name: { marginBottom: 14 },
});
