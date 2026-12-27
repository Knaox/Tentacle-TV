import { useCallback, useEffect, useMemo, useRef } from "react";
import { StyleSheet, View } from "react-native";
import { useIsFocused } from "@react-navigation/native";
import { useLocalSearchParams, useRouter } from "expo-router";
import { useTranslation } from "react-i18next";
import { useCoreFeature, useCoreQuery, useFunctionHere } from "@tentacle-tv/api-client";
import type { DiscoveryRecoPageView } from "@tentacle-tv/core/generated/DiscoveryRecoPageView";
import { Button, GiantTitle, Gutter, Message, PageBelow, SkinProvider, useKitSize, useLook } from "@/kit";
import { ScreenScroll } from "@/kit/navigation";
import { PageRefresh } from "@/kit/navigation/PageRefresh";
import { useHeaderFace } from "@/kit/shell/shellStore";
import { ShellHeader } from "@/kit/shell/ShellHeader";
import { densityOf } from "@/components/titles/LibraryCard";
import { RecoFilterSheet } from "@/components/reco/filters/RecoFilterSheet";
import { Alternatives } from "@/components/reco/page/Alternatives";
import { ForYouHeader } from "@/components/reco/page/ForYouHeader";
import { ForYouWaiting } from "@/components/reco/page/ForYouWaiting";
import { NewerPill } from "@/components/reco/page/NewerPill";
import { RecoBanner } from "@/components/reco/page/RecoBanner";
import { RefineTeaser } from "@/components/reco/page/RefineTeaser";
import { Spotlight } from "@/components/reco/page/Spotlight";
import { sectionOf, setForYou, useForYou } from "@/components/reco/page/forYouStore";
import { useRecoVisit } from "@/components/reco/page/useRecoVisit";
import { LikedActors } from "@/components/reco/people/LikedActors";
import { RecoShelf } from "@/components/reco/RecoShelf";
import { useDismissReco } from "@/components/reco/useDismissReco";
import { TimeBudget } from "@/components/reco/time/TimeBudget";
import { usePullToRefresh } from "@/hooks/usePullToRefresh";
import { RefineScreen } from "@/screens/RefineScreen";

/**
 * L'onglet « Pour vous » : ce qu'on vous propose, et « Affiner », qui le corrige. Une seule des deux sections est montée. Un
 * lien profond (`/for-you?section=refine`) ouvre la seconde.
 */
export function ForYouScreen() {
  const { section: asked } = useLocalSearchParams<{ section?: string | string[] }>();
  const { pad } = useKitSize();
  const { section } = useForYou();
  const refines = useCoreFeature("discovery.refine");
  useEffect(() => { if (asked !== undefined) setForYou({ section: sectionOf(asked) }); }, [asked]);
  const refine = section === "refine" && refines;
  return (
    <View style={st.fill}>
      {refine ? <RefineScreen /> : <Feed />}
      {/* Sur téléphone, l'en-tête vit dans la coquille (`(tabs)/_layout`) ; sur tablette, dans la page. */}
      {pad ? <ShellHeader pieces={HEADER_PIECES} /> : null}
    </View>
  );
}

function Feed() {
  const visit = useRecoVisit();
  const lead = visit.page?.spotlight?.choices[0];
  const look = useLook(lead ? { id: lead.jellyfinItemId ?? lead.key, pictures: [lead.haloUrl].filter((url): url is string => !!url) } : THEME);
  useHeaderFace("for-you", look);
  return <SkinProvider face={look}><FeedPage visit={visit} /></SkinProvider>;
}

const THEME = { id: "" };
const HEADER_PIECES = { "for-you": ForYouHeader } as const;

function FeedPage({ visit }: { visit: ReturnType<typeof useRecoVisit> }) {
  const { t } = useTranslation();
  const router = useRouter();
  const focused = useIsFocused();
  const { pad } = useKitSize();
  const { filtersOpen } = useForYou();
  const { page, drop, refresh } = visit;
  // La grille de « Vos goûts » vient du serveur Tentacle. En connexion directe, on dit ses goûts dans « Affiner ».
  const grid = useFunctionHere("server.config");
  const openTaste = useCallback(() => (grid ? router.push("/taste") : setForYou({ section: "refine" })), [grid, router]);
  useFirstTaste(page, focused && grid, openTaste);
  useEffect(() => { setForYou({ filterable: !!page && page.rows.length > 0 }); }, [page]);

  const onDismiss = useDismissReco({ drop, back: refresh });
  const pull = usePullToRefresh(refresh);

  const rows = useMemo(() => (page?.rows ?? []).filter((row) => row.forYou && row.items.length > 0), [page]);
  const suggested = useMemo(() => rows.flatMap((row) => row.items.map((card) => card.jellyfinItemId)).filter((id): id is string => id !== null).filter((id, i, all) => all.indexOf(id) === i).slice(0, 60), [rows]);
  const [lead, ...others] = page?.spotlight?.choices ?? [];
  const density = densityOf(page?.cardDensity);

  // Sans serveur, rien ne s'éteint dans les réglages : il manque seulement des goûts.
  const banner = !grid && page?.banner === "disabled" ? "cold" : page?.banner;

  const body = page ? (
    <Gutter style={lead ? (pad ? st.firstPad : st.first) : undefined}>
      {lead ? null : <GiantTitle size="page" max={92} lines={1}>{t("swipe:sectionForYou")}</GiantTitle>}
      {page.rows.length === 0 && !page.generating ? <Nothing page={page} /> : null}
      <TimeBudget suggested={suggested} />
      {banner && page.rows.length > 0 ? <RecoBanner banner={banner} onCold={openTaste} /> : null}
      {lead ? <Alternatives items={others} /> : null}
      {rows.map((row, index) => (
        <View key={row.key}>
          <RecoShelf row={row} density={density} onDismiss={onDismiss} />
          {page.teaserAfter === index ? <RefineTeaser /> : null}
        </View>
      ))}
      {page.canPersonalize ? <LikedActors /> : null}
    </Gutter>
  ) : null;

  return (
    <>
      <ScreenScroll
        belowHeader={!lead && !(visit.status === "loading" && !page)}
        contentContainerStyle={!lead && pad ? st.belowPadHeader : undefined}
        refreshControl={<PageRefresh scene={!!lead} refreshing={pull.refreshing} onRefresh={pull.onRefresh} />}
      >
        {page ? (lead ? <><Spotlight item={lead} onDismiss={onDismiss} /><PageBelow>{body}</PageBelow></> : body)
          : visit.status === "refused"
            ? <Gutter style={st.problem}><Message art="sad" title={t("reco:loadError")}><Button kind="action" busy={pull.refreshing} onPress={pull.onRefresh}>{t("common:retry")}</Button></Message></Gutter>
            : <ForYouWaiting />}
      </ScreenScroll>
      {visit.newer ? <NewerPill onPress={visit.showPending} /> : null}
      <RecoFilterSheet visible={filtersOpen} onClose={closeFilters} />
    </>
  );
}

const closeFilters = () => setForYou({ filtersOpen: false });

/** Rien à recommander : on dit pourquoi, et qui peut y changer quelque chose. */
function Nothing({ page }: { page: DiscoveryRecoPageView }) {
  const { t } = useTranslation();
  const router = useRouter();
  if (!page.tmdbConfigured) return <Message style={st.nothing} title={t("reco:tvTmdbOffTitle")} text={t("reco:tmdbOffDeviceHint")} />;
  if (page.state === "disabled") {
    return <Message style={st.nothing} title={t("homeMobile:recoOffTitle")} text={t("reco:disabledBody")}><Button onPress={() => router.push("/settings/personalization")}>{t("reco:disabledCta")}</Button></Message>;
  }
  return <Message style={st.nothing} title={t("reco:tvEmptyTitle")} text={t(page.filterKey === "all" ? "reco:tvEmpty" : "reco:filterEmpty")} />;
}

/** Un compte neuf : « Vos goûts » s'ouvre d'elle-même, une fois par compte et par appareil (le moteur le retient). */
function useFirstTaste(page: DiscoveryRecoPageView | null, focused: boolean, open: () => void) {
  const cold = page?.state === "cold" && page.tmdbConfigured;
  const acked = useCoreQuery(cold ? { domain: "discovery", type: "coldStartAcked" } : null).data;
  const opened = useRef(false);
  useEffect(() => {
    if (!cold || acked !== false || !focused || opened.current) return;
    opened.current = true;
    open();
  }, [cold, acked, focused, open]);
}

const st = StyleSheet.create({
  fill: { flex: 1 },
  first: { marginTop: -18 },
  firstPad: { marginTop: -22 },
  problem: { paddingTop: 24 },
  nothing: { marginTop: 20, marginBottom: 12 },
  belowPadHeader: { paddingTop: 100 },
});
