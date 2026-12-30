import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { i18n, type MediaItem } from "@tentacle-tv/shared";
import { DetailView, type DetailViewProps } from "../../../src/redesign/screens/detail/DetailView";
import { ActionSheetView } from "../../../src/redesign/screens/sheet/ActionSheetView";
import { detailSkin } from "../../../src/redesignWiring/detail/detailImages";
import type { BenchData } from "../data/benchData";
import { actionsOf, backdropOf, episodesOf, headerOf, watchStateOf } from "../data/detailModels";
import { creditsOf, extrasExample, sagaOf, similarOf } from "../data/detailSectionModels";
import { seriesOf } from "../data/models";
import { navOf } from "../data/screenModels";
import { librarySheet } from "../data/sheetModels";
import type { BenchScene } from "./types";

/**
 * La fiche, sur les vraies données du compte : un film et sa collection, un
 * film en cours, One Piece (reprise en saison 11, 80 épisodes), Bleach jamais
 * commencée, un épisode, une série dans Ma liste et les favoris. Les états que
 * le compte n'a pas (extras, rappel des bandes-annonces, titre très long, sans
 * image ni note, sans titre proche) se montrent sur une COPIE d'un vrai titre —
 * « (exemple) ». Les pages de l'artefact, elles, sont dans `lettre/fiches`.
 */

const t = (key: string, options?: Record<string, unknown>) => i18n.t(key, options) as string;

export const ID = {
  michael: "ebcad8f8c68e52fd24bd0eb19cfae136",
  pride: "e86346a08c2bb2900795777307b0a32d",
  avatar: "8691fdd93af7c11da75013ecc6a67ac0",
  onePiece: "1e98cd83a1295aeb9336e87a46afe1d6",
  onePieceS1: "7388d3fa9a1bf019d8ec3fba0521b371",
  onePieceS13: "8931b0c1655493246c867eeea56c6a36",
  onePieceS1E3: "b4a8e13e90030bf8c809a8f535da5cd8",
  bleach: "37ef170883b345300ba7bdabcca7c084",
  rick: "c2e997cc19afc07f6310f6f86ba1f648",
  shawshank: "fcfbd7a81518be2f40de85b0d1ccd46f",
  chihiro: "a00587f4aa390f0e9aa9fc37bb11a35c",
} as const;

interface Options {
  seasonId?: string;
  /** Retouche d'EXEMPLE sur une copie de l'élément (logo retiré, note posée…). */
  patch?: (item: MediaItem) => MediaItem;
  tweak?: (props: DetailViewProps, data: BenchData) => DetailViewProps;
}

/** Tout ce que l'intégration tirera des hooks, tiré de l'instantané. */
export function detailOf(data: BenchData, id: string, options: Options = {}): DetailViewProps {
  const found = data.item(id);
  const nav = navOf(data, "");
  if (!found) return { nav, header: null, skin: detailSkin(undefined), error: { title: `${id} : absent de l'instantané` } };
  const item = options.patch ? options.patch(found) : found;
  const series = item.Type === "Episode" ? seriesOf(data, item) : undefined;
  const seriesId = item.Type === "Series" ? item.Id : item.SeriesId ?? undefined;
  // Sans ses épisodes dans l'instantané, l'état de visionnage est inconnu —
  // pas « terminée » : la pilule garde « Lecture ».
  const watch = item.Type === "Series" && data.snapshot.seasons[item.Id]?.length ? watchStateOf(data, item.Id) : undefined;
  const props: DetailViewProps = {
    nav,
    header: headerOf(data, item, watch),
    actions: actionsOf(data, item, watch),
    backdropUri: backdropOf(data, item),
    skin: detailSkin(item, series),
    episodes: seriesId
      ? episodesOf(data, seriesId, {
          watch,
          seasonId: options.seasonId ?? (item.Type === "Episode" ? item.SeasonId ?? undefined : undefined),
          currentEpisodeId: item.Type === "Episode" ? item.Id : undefined,
        })
      : undefined,
    credits: series ? null : creditsOf(item),
    saga: item.Type === "Movie" ? sagaOf(data, item) : null,
    similar: series ? [] : similarOf(data, item),
    complete: true,
  };
  return options.tweak ? options.tweak(props, data) : props;
}

/** Les images à précharger : ce que le premier écran et la section ancrée montrent. */
export function imagesOf(props: DetailViewProps): string[] {
  const anchor = props.episodes?.anchorIndex ?? 0;
  return [
    props.backdropUri,
    props.posterUri,
    ...(props.episodes?.episodes ?? []).slice(anchor, anchor + 5).map((e) => e.imageUri),
    ...(props.extras ?? []).map((e) => e.imageUri),
    ...(props.saga?.cards ?? []).map((c) => c.posterUri),
    ...(props.similar ?? []).slice(0, 7).map((c) => c.posterUri),
  ].filter((uri): uri is string => !!uri);
}

const HOLD = () => undefined;

/** La fiche vivante : un onglet de saison choisi au simulateur change la saison. */
function DetailScene({ data, build }: { data: BenchData; build: (data: BenchData, seasonId?: string) => DetailViewProps }) {
  const { i18n: live } = useTranslation();
  const [seasonId, setSeasonId] = useState<string | undefined>(undefined);
  const props = useMemo(() => build(data, seasonId), [build, data, seasonId, live.language]); // eslint-disable-line react-hooks/exhaustive-deps
  return <DetailView {...props} onSelectSeason={setSeasonId} onLongPressEpisode={HOLD} />;
}

type Build = (data: BenchData, seasonId?: string) => DetailViewProps;

const buildPride: Build = (data) => detailOf(data, ID.pride);

/** « Noter » sur la fiche : la feuille réduite à ses étoiles, posée sur la fiche qui l'ouvre. */
function RateScene({ data }: { data: BenchData }) {
  const item = data.item(ID.pride);
  const sheet = item ? librarySheet(data, item, "poster") : null;
  return (
    <>
      <DetailScene data={data} build={buildPride} />
      {sheet ? <ActionSheetView header={sheet.header} actions={sheet.actions} rating={{ current: null }} /> : null}
    </>
  );
}

function scene(id: string, label: string, focusKeys: string[], build: Build): BenchScene {
  return {
    id: `fiche/${id}`,
    group: "Fiche",
    label,
    focusKeys,
    settleMs: 1800,
    images: (data) => imagesOf(build(data)),
    render: (data) => <DetailScene data={data} build={build} />,
  };
}

const HEADER_KEYS = ["detail:primary", "detail:list", "detail:favorite", "detail:watched", "detail:rate"];

/** Un film sans rien : ni image, ni note, ni titre proche — le générique ferme la page. */
const bare = (item: MediaItem): MediaItem => ({ ...item, CommunityRating: undefined, BackdropImageTags: [] });
const LONG_TITLE = "Orgueil et Préjugés et Zombies : l’incroyable et véritable histoire de la famille Bennet";

export const DETAIL_SCENES: BenchScene[] = [
  scene("film-saga", "Film, collection et titres proches (Michael)", [...HEADER_KEYS, "saga:0", "saga:1", "similar:1"], (data) =>
    detailOf(data, ID.michael)),
  scene("film-reprise", "Film en cours (Orgueil et Préjugés)", ["detail:primary", "detail:list", "similar:0"], (data) =>
    detailOf(data, ID.pride)),
  scene("film-titre-long", "Un titre très long (exemple)", ["detail:primary"], (data) =>
    detailOf(data, ID.pride, { patch: (item) => ({ ...item, Name: LONG_TITLE }) })),
  scene("film-nu", "Sans image de fond ni note, le générique ferme la page (exemple)", ["detail:primary"], (data) =>
    detailOf(data, ID.avatar, {
      patch: bare,
      tweak: (props) => ({ ...props, backdropUri: undefined, posterUri: data.image(ID.avatar, "Primary"), saga: null, similar: [], extras: [] }),
    })),
  scene("film-sans-affiche", "Ni image de fond, ni affiche, ni résumé (exemple)", ["detail:primary"], (data) =>
    detailOf(data, ID.avatar, {
      patch: (item) => ({ ...bare(item), Overview: undefined }),
      tweak: (props) => ({ ...props, backdropUri: undefined }),
    })),
  scene("serie", "Série, reprise S11 · E58 (One Piece)", ["detail:primary", "season:11", "season:12", "episode:57", "episode:58", "similar:0"], (data, seasonId) =>
    detailOf(data, ID.onePiece, { seasonId })),
  scene("serie-saison-1", "Série, saison 1 : vus (One Piece)", ["season:1", "episode:0", "episode:2"], (data, seasonId) =>
    detailOf(data, ID.onePiece, { seasonId: seasonId ?? ID.onePieceS1 })),
  scene("serie-saison-80", "Saison de 80 épisodes (One Piece S13)", ["season:13", "episode:0", "episode:1"], (data, seasonId) =>
    detailOf(data, ID.onePiece, { seasonId: seasonId ?? ID.onePieceS13 })),
  scene("serie-24-saisons", "Vingt-quatre saisons (exemple)", ["season:21", "season:23", "episode:0"], (data) =>
    detailOf(data, ID.onePiece, {
      tweak: (props) => ({
        ...props,
        episodes: props.episodes && {
          ...props.episodes,
          selectedSeasonId: "s22",
          seasons: Array.from({ length: 24 }, (_, i) => ({ id: `s${i + 1}`, label: `Saison ${i + 1}`, episodeCount: 12 + ((i * 7) % 15) })),
        },
      }),
    })),
  scene("serie-chargement-saison", "Saison en chargement (One Piece)", ["season:11"], (data) =>
    detailOf(data, ID.onePiece, { tweak: (props) => ({ ...props, episodes: props.episodes && { ...props.episodes, episodes: null } }) })),
  scene("bleach", "Série jamais commencée (Bleach)", ["detail:primary", "season:0", "episode:0"], (data, seasonId) =>
    detailOf(data, ID.bleach, { seasonId })),
  scene("serie-favori", "Série dans Ma liste et favorite (Rick et Morty)", ["detail:list", "detail:favorite"], (data) =>
    detailOf(data, ID.rick)),
  scene("episode", "Épisode (One Piece S1 · E3)", ["detail:primary", "detail:series", "episode:2"], (data) =>
    detailOf(data, ID.onePieceS1E3)),
  scene("bonus", "Extras (exemple)", ["extra:0", "extra:3"], (data) =>
    detailOf(data, ID.shawshank, { tweak: (props, d) => ({ ...props, extras: extrasExample(d, d.item(ID.shawshank)!) }) })),
  scene("note-perso", "Note perso posée (exemple)", ["detail:rate", "detail:primary"], (data) =>
    detailOf(data, ID.chihiro, { tweak: (props) => ({ ...props, actions: props.actions && { ...props.actions, rating: { score: 8 } } }) })),
  {
    id: "fiche/noter",
    group: "Fiche",
    label: "« Noter » : le panneau réduit à la note, sur la fiche",
    focusKeys: ["sheet:scale:5", "sheet:scale:8", "sheet:action:play"],
    settleMs: 1800,
    images: (data) => imagesOf(buildPride(data)),
    render: (data) => <RateScene data={data} />,
  },
  scene("rappel-bandes-annonces", "Rappel « bandes-annonces » (exemple)", ["detail:primary"], (data) =>
    detailOf(data, ID.pride, { tweak: (props) => ({ ...props, showTrailerHint: true }) })),
  scene("chargement", "Chargement", [], (data) => ({ nav: navOf(data, ""), header: null, skin: detailSkin(data.item(ID.michael)) })),
  scene("erreur", "Erreur", ["status:primary"], (data) => ({
    nav: navOf(data, ""),
    header: null,
    skin: detailSkin(undefined),
    error: { title: t("common:contentErrorTitle"), message: t("common:contentErrorMessage") },
  })),
];
