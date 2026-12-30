import {
  buildSagaView,
  i18n,
  type ExternalSearchItem,
  type MediaItem,
  type SagaInfo,
  type SagaMember,
} from "@tentacle-tv/shared";
import type { TFunction } from "i18next";
import type { CardModel } from "../../../src/redesign/cards/cardTypes";
import { absentCard, notInLibrary, tmdbPosterUri } from "../../../src/redesignWiring/cards/absentCards";
import { creditsOf as wiredCreditsOf } from "../../../src/redesignWiring/detail/detailPeople";
import { sagaHeadOf } from "../../../src/redesignWiring/detail/sagaModel";
import type { CreditsModel, ExtraModel, SagaModel } from "../../../src/redesign/screens/detail/detailTypes";
import type { BenchData } from "./benchData";
import { cardOf, yearOf } from "./models";

/**
 * Le bas de la fiche : le générique (les `People` et `Studios` de l'item), la
 * collection du film (`buildSagaView`), les titres proches
 * (des cartes au modèle partagé), et des extras d'EXEMPLE — le compte de test
 * n'en a aucun.
 */

const t = (key: string, options?: Record<string, unknown>) => i18n.t(key, options) as string;

/** Le générique : la fonction de l'app, dans la langue du banc. */
export const creditsOf = (item: MediaItem): CreditsModel | null => wiredCreditsOf(item, t);

/**
 * La saga : la réponse RÉELLE de `/api/sagas`, les films de la bibliothèque,
 * et les volets manquants tirés des `parts` de TMDB — leur affiche quand la
 * réponse la porte (`posterPath`, serveurs récents) ou que la scène les
 * fournit (`posters`, l'instantané étant d'avant), grisée, sinon un cadre
 * titre et année ; le badge « Pas dans la bibliothèque », comme dans l'app
 * (`absentCard`).
 */
export function sagaOf(data: BenchData, item: MediaItem, posters: Record<number, string> = {}): SagaModel | null {
  const raw = data.snapshot.detail?.[item.Id]?.saga as { collectionId: number; saga: SagaInfo | null; members: SagaMember[] } | undefined;
  if (!raw?.saga) return null;
  const owned = new Set(raw.members.map((member) => member.tmdbId));
  const missing: ExternalSearchItem[] = raw.saga.parts
    .filter((part) => !owned.has(part.tmdbId))
    .map((part) => ({
      id: String(part.tmdbId),
      kind: "movie",
      title: part.title,
      year: part.releaseDate ? Number(part.releaseDate.slice(0, 4)) : null,
      subtitle: null,
      imageUrl: tmdbPosterUri(part.posterPath ?? posters[part.tmdbId]) ?? null,
      href: "",
      badge: null,
      tmdbId: part.tmdbId,
    }));
  const view = buildSagaView({
    response: { collectionId: raw.collectionId, saga: raw.saga, members: raw.members },
    items: data.items(raw.members.map((member) => member.itemId)),
    external: [{ pluginId: "tmdb", items: missing }],
    currentId: item.Id,
  });
  if (!view) return null;
  return {
    ...sagaHeadOf(view, i18n.t),
    cards: view.entries.map((entry) =>
      entry.kind === "library"
        ? cardOf(data, entry.item, yearOf(entry.item))
        : absentCard({ id: entry.key, title: entry.item.title, year: entry.item.year, posterUri: entry.item.imageUrl ?? undefined, absent: notInLibrary(t as TFunction) }),
    ),
  };
}

export function similarOf(data: BenchData, item: MediaItem): CardModel[] {
  return data.items(data.snapshot.detail?.[item.Id]?.similar).map((it) => cardOf(data, it, yearOf(it)));
}

/**
 * Des extras d'EXEMPLE (le compte n'en a pas) : les libellés de genre que
 * Jellyfin donne aux fichiers (`extraKindLabel`), sur les VRAIES images du
 * titre — et une vidéo distante retirée, grisée.
 */
export function extrasExample(data: BenchData, item: MediaItem): ExtraModel[] {
  const backdrop = data.image(item.Id, "Backdrop");
  const thumb = data.image(item.Id, "Thumb") ?? backdrop;
  return [
    { id: "trailer", title: t("common:extraKindTrailer"), subtitle: t("common:trailerVersion_vostfr"), imageUri: backdrop },
    { id: "bts", title: t("common:extraKindBehindTheScenes"), subtitle: t("tvDetail:extra"), imageUri: thumb },
    { id: "interview", title: t("common:extraNumbered", { kind: t("common:extraKindInterview"), number: 1 }), subtitle: t("tvDetail:extra"), imageUri: backdrop },
    { id: "teaser", title: t("common:extraKindTeaser"), subtitle: t("tvDetail:extra"), imageUri: thumb, unavailable: true },
  ];
}
