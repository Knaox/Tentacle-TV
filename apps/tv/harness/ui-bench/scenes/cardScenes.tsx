import { useEffect, useMemo, useState } from "react";
import { Image, StyleSheet, View } from "react-native";
import { i18n, type MediaItem } from "@tentacle-tv/shared";
import { TV_STAGE } from "@tentacle-tv/theme";
import { OPEN_PAGE, type CardSize } from "@tentacle-tv/tv-core";
import { CardSizeProvider } from "../../../src/redesign/cards/cardSizeMode";
import type { CardModel } from "../../../src/redesign/cards/cardTypes";
import { TrailerPreviewProvider, usePreviewZoneCard, usePreviewZoneState, usePreviewZoneStore, type PreviewZoneRenderer } from "../../../src/redesign/cards/trailerPreviewPort";
import { OpenCardPage, useOpenCardMetrics } from "../../../src/redesign/openRow/OpenCardPage";
import { OpenRowSection } from "../../../src/redesign/openRow/OpenRowSection";
import { PreviewStage } from "../../../src/redesign/previewZone/PreviewStage";
import { zoneModelOfCard } from "../../../src/redesign/previewZone/zoneModel";
import { MediaRow } from "../../../src/redesign/rows/MediaRow";
import { colors } from "../../../src/redesign/theme/tokens";
import { remainingOf } from "../../../src/redesignWiring/detail/detailModels";
import { episodeLabel, metaOf } from "../../../src/redesignWiring/hero/heroModel";
import { episodeRowSubtitle } from "../../../src/redesignWiring/home/homeSubtitles";
import { absentSearchCards } from "../data/absentModels";
import type { BenchData } from "../data/benchData";
import { filterCatalog, libraryOf } from "../data/libraryModels";
import { cardOf, resumeSubtitle, yearOf } from "../data/models";
import { DEFAULT_FILTERS } from "../../../src/hooks/libraryCatalogParams";
import type { BenchScene } from "./types";

/**
 * Les CARTES seules, hors de tout écran (« Mue TV ») : la carte qui s'ouvre et
 * ce qu'elle dit, sa bande-annonce, un titre absent, les états d'une affiche,
 * les vignettes 16:9 — sur les vraies données du compte. La scène de la page
 * est celle de l'app (`PreviewStage`), avec une image fixe pour vidéo.
 */

const t = (key: string, options?: Record<string, unknown>) => i18n.t(key, options) as string;
const HOLD = () => undefined;
const PLAYING = { paused: false, muted: false };

type Mode = "details" | "watching";

/** La scène d'une page : les détails du titre focalisé, comme une fois le focus tenu, et au besoin sa « vidéo ». */
function stageOf(data: BenchData, mode: Mode): PreviewZoneRenderer {
  return function BenchStage({ stage }) {
    const store = usePreviewZoneStore();
    return store && stage ? <StageBody data={data} mode={mode} store={store} rect={stage.card} /> : null;
  };
}

function StageBody({ data, mode, store, rect }: {
  data: BenchData;
  mode: Mode;
  store: NonNullable<ReturnType<typeof usePreviewZoneStore>>;
  rect: Parameters<typeof PreviewStage>[0]["rect"];
}) {
  const { focused } = usePreviewZoneState(store);
  const card = usePreviewZoneCard(store);
  const [live, setLive] = useState<string | null>(null);
  const item = card ? data.item(card.id) : undefined;
  const model = useMemo(() => {
    if (!card) return null;
    if (!item) return zoneModelOfCard(card, null);
    // Les détails de l'app (`useZoneDetails`) : ceux d'un épisode commencent par son repère et son nom.
    const meta = item.Type === "Episode" ? [episodeLabel(item), ...metaOf(item, i18n.t, { genres: 0 })] : metaOf(item, i18n.t);
    return zoneModelOfCard(card, { meta, synopsis: item.Overview ?? undefined });
  }, [card, item]);
  useEffect(() => store.setInfo({ model, watching: live }), [store, model, live]);
  const uri = card?.billboard?.backdropUri ?? card?.landscapeUri;
  return (
    <PreviewStage
      rect={rect}
      subjectKey={card?.id ?? null}
      video={uri ? <Image source={{ uri }} style={StyleSheet.absoluteFill} resizeMode="cover" /> : null}
      videoShown={mode === "watching" && focused && uri !== undefined}
      remote={mode === "watching" ? PLAYING : null}
      onLiveChange={setLive}
    />
  );
}

interface Row {
  key: string;
  title: string;
  count?: number;
  cards: CardModel[];
  okHint?: string;
}

function OpenRows({ rows }: { rows: Row[] }) {
  const metrics = useOpenCardMetrics();
  return (
    <OpenCardPage>
      <View style={styles.rows}>
        {rows.map((row) => (
          <OpenRowSection key={row.key} rowKey={row.key} title={row.title} count={row.count} cards={row.cards} metrics={metrics} okHint={row.okHint} onLongPressCard={HOLD} />
        ))}
      </View>
    </OpenCardPage>
  );
}

function OpenScene({ data, rows, mode = "details", size = "normal" }: { data: BenchData; rows: (data: BenchData) => Row[]; mode?: Mode; size?: CardSize }) {
  const zone = useMemo(() => stageOf(data, mode), [data, mode]);
  const shown = useMemo(() => rows(data), [data, rows]);
  return (
    <CardSizeProvider size={size}>
      <TrailerPreviewProvider zone={zone}>
        <View style={styles.page}><OpenRows rows={shown} /></View>
      </TrailerPreviewProvider>
    </CardSizeProvider>
  );
}

const poster = (data: BenchData) => (item: MediaItem): CardModel => ({ ...cardOf(data, item, yearOf(item)), remaining: remainingOf(item, t) });
const filmsOf = (data: BenchData) => filterCatalog(data, libraryOf(data, "movies")?.id, DEFAULT_FILTERS);

function filmRows(data: BenchData): Row[] {
  const films = filmsOf(data).map(poster(data));
  const why = data.snapshot.shelves.flatMap((shelf) => data.items(shelf.itemIds, 8)).slice(0, 8).map((item) => ({ ...poster(data)(item), focusNote: t("reco:reasons.genre", { genre: "science-fiction", defaultValue: "Parce que vous aimez la science-fiction" }) }));
  return [
    { key: "films", title: t("common:latestAdditions", { name: "Films" }), count: films.length, cards: films.slice(0, 12) },
    { key: "why", title: t("nav:forYou"), cards: why },
  ];
}

function resumeRows(data: BenchData): Row[] {
  const resume = data.list("resume").map((item) => ({ ...cardOf(data, item, resumeSubtitle(item), "item"), remaining: remainingOf(item, t) }));
  const next = data.list("nextUp").map((item) => cardOf(data, item, episodeRowSubtitle(item), "item"));
  return [
    { key: "resume", title: t("common:resumeWatching"), cards: resume, okHint: t("cards:okPlay") },
    { key: "nextUp", title: t("common:nextEpisodes"), cards: next, okHint: t("cards:okPlay") },
  ];
}

function absentRows(data: BenchData): Row[] {
  const absent = absentSearchCards(data);
  return [
    { key: "absent", title: t("requests:searchRowTitle", { defaultValue: "À demander" }), cards: absent },
    { key: "arriving", title: t("requests:mine", { defaultValue: "Mes demandes" }), cards: absent.filter((card) => card.absent?.arrival) },
  ];
}

/** Toutes les marques d'une affiche : vue, commencée, dans Ma liste, favorite, notée, sans image, au titre interminable. */
function stateRows(data: BenchData): Row[] {
  const [a, b, c, d, e, f] = filmsOf(data).map(poster(data));
  if (!f) return [];
  const states = (card: CardModel, statuses: CardModel["markers"]["statuses"], more: Partial<CardModel> = {}): CardModel => ({ ...card, markers: { ...card.markers, statuses }, ...more });
  const cards = [
    states(a, ["watchlist", "favorite", "watched"], { markers: { ...a.markers, statuses: ["watchlist", "favorite", "watched"], userScore: 9 } }),
    states(b, ["watched"]),
    states(c, ["watchlist"], { progress: 0.62, remaining: t("media:detailRemainingMinutes", { count: 48 }) }),
    states(d, [], { posterUri: undefined, landscapeUri: undefined }),
    states(e, ["favorite"], { progress: 0.08, remaining: t("media:detailRemainingMinutes", { count: 112 }) }),
  ];
  const long = states(f, ["watchlist"], { title: "Docteur Folamour, ou comment j'ai appris à ne plus m'en faire et à aimer la bombe", progress: 0.4, remaining: t("media:detailRemainingMinutes", { count: 57 }) });
  return [
    { key: "states", title: "États", cards },
    { key: "long", title: "Titre long", cards: [long, ...cards] },
  ];
}

function Wides({ data }: { data: BenchData }) {
  const resume = data.list("resume").map((item) => cardOf(data, item, resumeSubtitle(item), "item"));
  const watched = data.list("watched").map((item) => cardOf(data, item, episodeRowSubtitle(item), "item"));
  const films = filmsOf(data).slice(0, 12).map(poster(data));
  return (
    <View style={[styles.page, styles.rows]}>
      <MediaRow rowKey="resume" title={t("common:resumeWatching")} cards={resume} variant="landscape" inset={TV_STAGE.contentLeft} onLongPressCard={HOLD} />
      <MediaRow rowKey="watched" title={t("common:alreadyWatched")} note={watched.length} cards={watched} variant="landscape" inset={TV_STAGE.contentLeft} onLongPressCard={HOLD} />
      <MediaRow rowKey="movies" title={t("common:movies", { defaultValue: "Films" })} cards={films} variant="poster" inset={TV_STAGE.contentLeft} onLongPressCard={HOLD} />
    </View>
  );
}

const images = (data: BenchData) =>
  [...filmsOf(data).slice(0, 10), ...data.list("resume", 6)].flatMap((item) => [data.image(item.Id, "Primary"), data.image(item.Id, "Backdrop")]).filter((uri): uri is string => uri !== undefined);

const scene = (id: string, label: string, focusKeys: string[], render: BenchScene["render"]): BenchScene => ({ id: `cartes/${id}`, group: "Cartes", label, focusKeys, settleMs: 1600, images, render });

export const CARD_SCENES: BenchScene[] = [
  scene("ouverte", "Une carte ouverte : l'affiche et son rabat", ["films:0", "why:0"], (data) => <OpenScene data={data} rows={filmRows} />),
  scene("repos", "Deux rangées au repos", ["aucune"], (data) => <OpenScene data={data} rows={filmRows} />),
  scene("reprise", "Une reprise ouverte : ce qu'il reste, OK lit", ["resume:0", "nextUp:0"], (data) => <OpenScene data={data} rows={resumeRows} />),
  scene("bande-annonce", "La bande-annonce dans la carte", ["films:0"], (data) => <OpenScene data={data} rows={filmRows} mode="watching" />),
  scene("absente", "Un titre absent, et une demande qui arrive", ["absent:1", "absent:2", "arriving:0"], (data) => <OpenScene data={data} rows={absentRows} />),
  scene("etats", "Vu, commencé, Ma liste, favori, sans affiche, titre long", ["states:0", "states:2", "long:0"], (data) => <OpenScene data={data} rows={stateRows} />),
  scene("petite", "Taille Petite", ["films:0"], (data) => <OpenScene data={data} rows={filmRows} size="small" />),
  scene("grande", "Taille Grande", ["films:0"], (data) => <OpenScene data={data} rows={filmRows} size="large" />),
  scene("vignettes", "Vignettes 16:9 et affiches qui ne s'ouvrent pas", ["resume:0", "watched:1", "movies:1"], (data) => <Wides data={data} />),
];

const styles = StyleSheet.create({
  page: { flex: 1, backgroundColor: colors.bgTop },
  rows: { paddingTop: OPEN_PAGE.anchorTop },
});
