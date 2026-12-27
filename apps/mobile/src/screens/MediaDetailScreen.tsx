import { memo, useCallback, useEffect, useMemo, useRef, useState } from "react";
import { StyleSheet, View } from "react-native";
import { useTranslation } from "react-i18next";
import { useCorePrefetch, useCoreQuery } from "@tentacle-tv/api-client";
import type { LibraryFicheView } from "@tentacle-tv/core/generated/LibraryFicheView";
import { Bone, Gutter, PageBelow, Scene, SkinProvider, useKitSize, useLook, useSceneHeight, Txt } from "@/kit";
import { AfterOpen, ScreenScroll, useScreenBack } from "@/kit/navigation";
import { TenStars } from "@/components/rating/TenStars";
import { Bill } from "@/components/detail/Bill";
import { Extras } from "@/components/detail/Extras";
import { Facts } from "@/components/detail/Facts";
import { PadActions, PhoneActions, PhoneMore } from "@/components/detail/FicheActions";
import { FicheBar } from "@/components/detail/FicheBar";
import { FicheImages } from "@/components/detail/FicheImages";
import { CollectionGrid, RelatedRows } from "@/components/detail/FicheRows";
import { FicheScene } from "@/components/detail/FicheScene";
import { LicensePanel } from "@/components/detail/LicensePanel";
import { LostPage } from "@/components/detail/LostPage";
import { MissingHint } from "@/components/detail/MissingHint";
import { Overview } from "@/components/detail/Overview";
import { FicheFaceProvider } from "@/components/detail/ficheFace";
import { ReelSection } from "@/components/detail/ReelSection";
import { SagaSection } from "@/components/detail/SagaSection";
import { useFicheTrailer } from "@/components/detail/useFicheTrailer";
import { VersionChips } from "@/components/detail/VersionChips";
import { ExtensionSlot } from "@/extensionViews/pages/ExtensionSlot";
import { SeasonsSection } from "@/components/episodes/SeasonsSection";
import { useConnectivity } from "@/offline/useConnectivity";
import { openTitleSheet } from "@/title/titleSheetStore";
import { ficheIntent, ficheLook } from "@/title/useAimTitle";
import { useKeepOffline } from "@/title/useKeepOffline";
import { useTitleGestures, type TitleGestures } from "@/title/useTitleGestures";

interface MediaDetailScreenProps {
  itemId: string;
  /** La saison où s'ouvrir (une carte regroupée des derniers ajouts). */
  openSeasonId?: string;
}

const GONE = new Set(["jellyfin_not_found", "jellyfin_forbidden", "unreadable"]);

/**
 * LA FICHE d'un titre : film, série, saison, épisode, collection. L'image d'abord, ses gestes, puis tout ce qu'on en
 * sait. Le moteur rend deux vues, le titre et ses gestes ; le bas de la page se demande une fois l'écran arrivé.
 */
export function MediaDetailScreen({ itemId, openSeasonId }: MediaDetailScreenProps) {
  const fiche = useCoreQuery(ficheIntent(itemId));
  const view = fiche.data;
  const gestures = useTitleGestures(itemId, view);
  // Pas de couleurs avant de connaître les images : demandées trop tôt, celles du thème prendraient le nom de celles du film.
  const face = useLook(view ? ficheLook(itemId, view) : { id: "" });
  const { state } = useConnectivity();
  const offline = state === "offline-auto" || state === "offline-manual";
  const lost = !view && fiche.status === "refused";
  const { reload } = fiche;
  // Le réseau revient : le titre qu'on n'avait pas ici se redemande tout seul.
  const cut = useRef(offline);
  useEffect(() => {
    if (cut.current && !offline && lost) void reload();
    cut.current = offline;
  }, [offline, lost, reload]);
  if (lost && offline) return <LostPage notHere onRetry={state === "offline-auto" ? () => void reload() : undefined} />;
  if (lost) return <LostPage onRetry={GONE.has(fiche.code ?? "") ? undefined : () => void reload()} />;
  return (
    <SkinProvider face={face}>
      <FicheFaceProvider value={face}>
        {view ? <Fiche view={view} gestures={gestures} openSeasonId={openSeasonId} reload={() => void fiche.reload()} /> : <Waiting />}
      </FicheFaceProvider>
      <Bar view={view} face={face} />
    </SkinProvider>
  );
}

function Bar({ view, face }: { view: LibraryFicheView | undefined; face: ReturnType<typeof useLook> }) {
  const { back } = useScreenBack();
  const more = useCallback(() => {
    // Sans la peau de la fiche : la feuille montre l'AFFICHE, et porte ses couleurs. Celles du décor mettaient un bouton bleu à côté d'une affiche rouge.
    if (view) openTitleSheet({ id: view.id, title: view.name, poster: view.posterWide ? null : view.posterUrl, onFiche: true, onDeleted: back });
  }, [view, back]);
  return <FicheBar title={view?.name ?? ""} face={face} onMore={view ? more : undefined} />;
}

/** Rien n'a encore répondu : l'image d'où l'on vient tient la scène, la page garde ses places. */
function Waiting() {
  const { pad } = useKitSize();
  const height = useSceneHeight("film");
  return (
    <ScreenScroll>
      <Scene height={height} waiting />
      <PageBelow>
        <Gutter style={st.body}>
          <Bone height={pad ? 78 : 56} radius={28} />
          <View style={st.waitRow}>{[0, 1, 2, 3].map((rank) => <Bone key={rank} width={54} height={54} radius={27} rank={rank} />)}</View>
          <Bone height={14} radius={7} rank={2} /><Bone height={14} radius={7} width="86%" rank={3} style={st.waitLine} />
        </Gutter>
      </PageBelow>
    </ScreenScroll>
  );
}

interface FicheProps {
  view: LibraryFicheView;
  gestures: TitleGestures;
  openSeasonId?: string;
  reload: () => void;
}

const Fiche = memo(function Fiche({ view, gestures, openSeasonId, reload }: FicheProps) {
  const { pad } = useKitSize();
  const [version, setVersion] = useState<string | null>(null);
  const [images, setImages] = useState(false);
  const keep = useKeepOffline(view);
  const trailer = useFicheTrailer(view);
  const shared = { view, gestures, keep, trailer, version };
  const prefetch = useCorePrefetch();
  // Les saisons d'une série se demandent dès sa fiche connue : elles sont là quand l'écran arrive.
  const seriesId = view.kind === "Series" ? view.id : view.seriesId;
  useEffect(() => { if (seriesId) void prefetch({ domain: "library", type: "ficheRow", row: { kind: "seasons", seriesId } }); }, [prefetch, seriesId]);
  const openImages = useMemo(() => (view.gallery.length > 0 ? () => setImages(true) : undefined), [view.gallery.length]);
  const versions = <VersionChips versions={view.versions} value={version ?? view.defaultVersion} onChange={setVersion} />;
  return (
    <>
      <ScreenScroll>
        <FicheScene view={view} onOpenImages={openImages}>
          {pad ? (
            <>
              {view.overview ? <Txt kind="lead" tone="ink2" lines={3} style={st.story}>{view.overview}</Txt> : null}
              <PadActions {...shared} />
            </>
          ) : null}
        </FicheScene>
        <PageBelow>
          <Gutter style={st.body}>
            {pad ? versions : (
              <>
                <PhoneActions {...shared} />
                {view.tagline ? <Txt kind="strong" style={st.tagline}>{view.tagline}</Txt> : null}
                {view.overview ? <Overview text={view.overview} lines={6} /> : null}
                {versions}
                <PhoneMore view={view} trailer={trailer} />
              </>
            )}
            <MissingHint view={view} reload={reload} />
            <AfterOpen height={620}>
              <Below view={view} gestures={gestures} trailer={trailer} seriesId={seriesId} openSeasonId={openSeasonId} />
            </AfterOpen>
          </Gutter>
        </PageBelow>
      </ScreenScroll>
      <FicheImages title={view.name} images={view.gallery} open={images} onClose={() => setImages(false)} />
    </>
  );
});

interface BelowProps extends Pick<FicheProps, "view" | "gestures" | "openSeasonId"> {
  trailer: ReturnType<typeof useFicheTrailer>;
  seriesId: string | null;
}

const TITLE_KIND: Readonly<Record<string, string>> = { Movie: "movie", Series: "tv" };

/** Ce que les extensions ont à dire de CE titre (connu de TMDB) : rien sinon, ni place, ni mot. */
function FicheExtensions({ view }: { view: LibraryFicheView }) {
  const kind = TITLE_KIND[view.kind];
  const title = kind && view.tmdbId ? `${kind}:${view.tmdbId}` : null;
  const params = useMemo(() => (title ? { title, item: view.id } : null), [title, view.id]);
  return params ? <ExtensionSlot place="title" params={params} /> : null;
}

/** Sous le pli : monté une fois l'écran arrivé. */
const Below = memo(function Below({ view, gestures, trailer, seriesId, openSeasonId }: BelowProps) {
  const { pad, wide } = useKitSize();
  const { t } = useTranslation("titleMobile");
  const rating = gestures.view?.rating;
  const facts = (
    <>
      {rating ? <View style={[st.rate, pad && st.ratePad]}><Txt kind="strong">{t("yourRating")}</Txt><TenStars score={rating.score} onRate={gestures.rate} /></View> : null}
      <Facts view={view} />
    </>
  );
  const reel = view.kind === "Movie" || view.kind === "Episode" ? <ReelSection view={view} /> : null;
  return (
    <>
      {/* Sur tablette la scène coupe le résumé à trois lignes : il se lit en entier ici. */}
      {pad && view.overview && view.overview.length > 210 ? <Overview text={view.overview} lines={8} style={st.padStory} /> : null}
      {view.kind === "BoxSet" ? <CollectionGrid id={view.id} /> : null}
      {seriesId ? (
        <SeasonsSection
          seriesId={seriesId}
          openSeasonId={openSeasonId ?? (view.kind === "Season" ? view.id : view.seasonId)}
          currentId={view.kind === "Episode" ? view.id : gestures.view?.play?.itemId ?? null}
        />
      ) : null}
      <FicheExtensions view={view} />
      {wide && view.cast.crew.length + view.cast.actors.length > 0 ? <View style={st.columns}><View style={st.first}>{reel}<Bill view={view} /></View><View style={st.second}>{facts}</View></View> : <>{reel}<Bill view={view} />{facts}</>}
      <Extras itemId={view.id} trailer={trailer} />
      {view.sagaCollectionId ? <SagaSection collectionId={view.sagaCollectionId} currentId={view.id} /> : null}
      <RelatedRows view={view} />
      {view.license ? <LicensePanel license={view.license} /> : null}
    </>
  );
});

const st = StyleSheet.create({
  body: { paddingTop: 16 },
  story: { maxWidth: 560, marginTop: 12 },
  padStory: { maxWidth: 760, marginTop: 24 },
  tagline: { marginBottom: 8 },
  columns: { flexDirection: "row", gap: 44 },
  rate: { flexDirection: "row", flexWrap: "wrap", alignItems: "center", justifyContent: "space-between", marginTop: 32, marginBottom: -12 },
  ratePad: { marginTop: 40 },
  first: { flex: 1.55, minWidth: 0 },
  second: { flex: 1, minWidth: 0 },
  waitRow: { flexDirection: "row", justifyContent: "space-between", marginHorizontal: 17, marginTop: 18, marginBottom: 44 },
  waitLine: { marginTop: 10 },
});
