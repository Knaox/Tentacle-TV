import { useCallback, useMemo, useRef } from "react";
import { useQuery } from "@tanstack/react-query";
import { useTranslation } from "react-i18next";
import {
  FAVORITE_SERIES_IDS_KEY,
  WATCHLIST_SERIES_IDS_KEY,
  seriesStateId,
  useFavoriteSeriesIds,
  useJellyfinClient,
  useMyRatings,
  useSeriesRatings,
  useWatchlistSeriesIds,
  userScoreFromRatings,
  type UserRatingEntry,
} from "@tentacle-tv/api-client";
import { cardRatingFor, missingSeriesRatingIds, resolveCardMarkers, trailerPreviewSubjectOfItem, type MediaItem } from "@tentacle-tv/shared";
import type { CardModel } from "../../redesign/cards/cardTypes";
import { legibleLogoOf } from "../hero/heroModel";
import { cardFactsOf, timeLeftOf } from "./cardFacts";
import { backdropUriOf, landscapeOf, paletteOfItem, POSTER_FALLBACK_LANDSCAPE_WIDTH, posterUriOf, progressOf } from "./cardArtwork";
import { cardQualityOf } from "./cardQuality";
import { useCardArtwork } from "./useCardArtwork";
import { sameCard } from "./sameCard";

/**
 * MediaItem → `CardModel` : ce que les cartes de la refonte reçoivent, déjà
 * résolu — marqueurs par le modèle partagé (`resolveCardMarkers`), images en
 * adresses prêtes, progression, lumière de l'œuvre, qualité (ses badges, ou
 * le titre à lire au focus — `cardQualityOf`).
 *
 * Les marqueurs se résolvent au niveau de la LISTE, pas de la carte : la vue
 * rend ses cartes elle-même, l'intégration ne peut pas y glisser un hook par
 * carte. Un seul abonnement donc, aux mêmes caches que `useCardMarkers` (Sets
 * Ma liste et favoris des séries, notes du compte) — patchés par les mêmes
 * mutations. Et des modèles STABLES : une carte dont rien n'a changé garde le
 * même objet, la carte mémoïsée ne se redessine pas.
 */

export interface CardModelOptions {
  /** La carte qui les rendra : vignette 16:9 ou affiche 2:3. */
  variant: "landscape" | "poster";
  /** La légende sous la carte, titre par titre (fonction stable de préférence). */
  subtitle?: (item: MediaItem) => string | undefined;
  /** Ce que la carte montre, pour la note : l'item (vignette d'épisode) ou sa
   *  série. Défaut : l'item pour une vignette, la série sinon. */
  scope?: "item" | "series";
  /** L'étiquette du coin haut-gauche (« +3 », « Découverte »). */
  badge?: (item: MediaItem) => string | undefined;
}

export type CardModelFactory = (
  item: MediaItem,
  options: CardModelOptions,
  /** Les notes des séries que les tuiles de lot n'ont pas (`useSeriesRatings`). */
  seriesRatings?: ReadonlyMap<string, number> | null,
) => CardModel;

interface MarkerContext {
  watchlist: ReadonlySet<string> | null;
  favorites: ReadonlySet<string> | null;
  ratings: readonly UserRatingEntry[] | null;
}

function useMarkerContext(): MarkerContext {
  // Ces deux-là lancent et gardent les requêtes des Sets ; les deux lectures
  // qui suivent ne font qu'observer le même cache, pour en tenir le tableau
  // lui-même — dont l'identité ne change qu'avec les données.
  useWatchlistSeriesIds();
  useFavoriteSeriesIds();
  const { data: watchlistIds } = useQuery<string[]>({ queryKey: WATCHLIST_SERIES_IDS_KEY, enabled: false });
  const { data: favoriteIds } = useQuery<string[]>({ queryKey: FAVORITE_SERIES_IDS_KEY, enabled: false });
  const { data: ratings } = useMyRatings();
  return useMemo(
    () => ({
      watchlist: watchlistIds ? new Set(watchlistIds) : null,
      favorites: favoriteIds ? new Set(favoriteIds) : null,
      ratings: ratings ?? null,
    }),
    [watchlistIds, favoriteIds, ratings],
  );
}

const scopeOf = (options: CardModelOptions) => options.scope ?? (options.variant === "landscape" ? "item" : "series");

/** Le titre d'une carte : la série pour un épisode (son visage), sinon l'item. */
export function cardTitleOf(item: MediaItem): string {
  return item.Type === "Episode" ? item.SeriesName ?? item.Name ?? "" : item.Name ?? "";
}

/** La fabrique de cartes : à composer soi-même (sagas, recommandations…). */
export function useCardModelFactory(): CardModelFactory {
  const client = useJellyfinClient();
  const context = useMarkerContext();
  const { t, i18n } = useTranslation();
  const language = i18n.language;
  // Les images à la taille des cartes réglée : un changement refait les cartes.
  const artwork = useCardArtwork();
  return useCallback<CardModelFactory>(
    (item, options, seriesRatings) => {
      const scope = scopeOf(options);
      const seriesId = seriesStateId(item);
      // Une affiche n'affiche la vignette qu'à défaut d'affiche, rognée dans son cadre 2:3.
      const landscape = options.variant === "poster" ? landscapeOf(client, item, POSTER_FALLBACK_LANDSCAPE_WIDTH) : landscapeOf(client, item, artwork.landscapeWidth);
      return {
        id: item.Id,
        title: cardTitleOf(item),
        subtitle: options.subtitle?.(item),
        facts: cardFactsOf(item, t, language) || undefined,
        synopsis: item.Overview ?? undefined,
        landscapeUri: landscape.uri,
        logoUri: landscape.logoUri,
        posterUri: posterUriOf(client, item, artwork.posterHeight),
        markers: resolveCardMarkers({
          item,
          communityRating: cardRatingFor(item, scope, seriesRatings).rating,
          userScore: context.ratings ? userScoreFromRatings(context.ratings, item, scope) : null,
          // Pas de série (film) ou Set pas encore là : le `UserData` répond.
          inWatchlist: seriesId && context.watchlist ? context.watchlist.has(seriesId) : undefined,
          isFavorite: seriesId && context.favorites ? context.favorites.has(seriesId) : undefined,
        }),
        progress: progressOf(item),
        badge: options.badge?.(item),
        remaining: timeLeftOf(item, t),
        palette: paletteOfItem(item),
        opensWall: item.Type === "BoxSet" ? true : undefined,
        quality: cardQualityOf(item),
        // La zone d'aperçu : le grand fond et le logo lisible, puis la bande-annonce au focus tenu.
        billboard: { backdropUri: backdropUriOf(client, item), logoUri: legibleLogoOf(client, item) },
        trailer: trailerPreviewSubjectOfItem(item) ?? undefined,
      };
    },
    [client, context, artwork, t, language],
  );
}

interface BuiltCard {
  item: MediaItem;
  rating: number | null;
  card: CardModel;
}
/** Une liste déjà construite, et avec quoi : la même recette rend la même carte. */
interface CardShelf {
  recipe: readonly unknown[] | null;
  built: ReadonlyMap<string, BuiltCard>;
}
const NO_SHELF: CardShelf = { recipe: null, built: new Map() };

const sameRecipe = (a: CardShelf["recipe"], b: CardShelf["recipe"]) => !!a && !!b && a.length === b.length && a.every((part, i) => part === b[i]);

/**
 * Les cartes d'une liste, en reprenant l'objet précédent de chaque titre qui n'a pas changé. Le même titre
 * (le même objet, la même note) avec la même recette n'est même pas refait : une page de plus ne construit que
 * ses titres neufs, au lieu de toute la rangée, pendant que la flèche est tenue. `recipe` nulle : tout se refait,
 * et se compare. Un titre en double ne garde que sa première carte.
 */
function stableCards(
  previous: CardShelf,
  items: readonly MediaItem[] | null | undefined,
  recipe: CardShelf["recipe"],
  ratingOf: (item: MediaItem) => number | null,
  build: (item: MediaItem) => CardModel,
): CardShelf {
  const built = new Map<string, BuiltCard>();
  const same = sameRecipe(previous.recipe, recipe);
  for (const item of items ?? []) {
    if (!item?.Id || built.has(item.Id)) continue;
    const old = previous.built.get(item.Id);
    const rating = ratingOf(item);
    if (same && old && old.item === item && old.rating === rating) {
      built.set(item.Id, old);
      continue;
    }
    const fresh = build(item);
    built.set(item.Id, { item, rating, card: old && sameCard(old.card, fresh) ? old.card : fresh });
  }
  return { recipe, built };
}

const cardsOf = (shelf: CardShelf): CardModel[] => Array.from(shelf.built.values(), (entry) => entry.card);

/** La note d'une série absente de la tuile : elle arrive après la carte, et la refait seule. */
const ratingWith = (options: CardModelOptions, seriesRatings: ReadonlyMap<string, number> | null | undefined) => (item: MediaItem) =>
  cardRatingFor(item, scopeOf(options), seriesRatings).rating;

/**
 * Les cartes d'une liste, stables d'un rendu à l'autre. Un titre présent deux
 * fois (deux lots de la même série dans les derniers ajouts) ne garde que sa
 * première carte : la rangée les clé par identifiant.
 */
export function useCardModels(items: readonly MediaItem[] | null | undefined, options: CardModelOptions): CardModel[] {
  const factory = useCardModelFactory();
  const missing = useMemo(() => missingSeriesRatingIds(items ?? []), [items]);
  const seriesRatings = useSeriesRatings(missing);
  const previous = useRef(NO_SHELF);
  const { variant, subtitle, scope, badge } = options;
  return useMemo(() => {
    const own = { variant, subtitle, scope, badge };
    previous.current = stableCards(previous.current, items, [factory, variant, subtitle, scope, badge], ratingWith(own, seriesRatings), (item) => factory(item, own, seriesRatings));
    return cardsOf(previous.current);
  }, [items, factory, seriesRatings, variant, subtitle, scope, badge]);
}

/** Construit les cartes d'une liste nommée ; `decorate` complète un modèle
 *  (raison d'une recommandation, étiquette « Découverte »…). */
export type CardListBuilder = (
  listKey: string,
  items: readonly MediaItem[] | null | undefined,
  options: CardModelOptions,
  decorate?: (item: MediaItem, card: CardModel) => CardModel,
) => CardModel[];

/**
 * Plusieurs listes de cartes stables, une par clé — pour un écran qui rend
 * toutes ses rangées d'un coup (l'accueil, « Pour vous ») et ne peut donc pas
 * appeler `useCardModels` rangée par rangée. À appeler pendant le rendu, dans
 * un `useMemo` qui dépend du constructeur rendu ici.
 */
export function useCardLists(seriesRatings?: ReadonlyMap<string, number> | null): CardListBuilder {
  const factory = useCardModelFactory();
  const lists = useRef(new Map<string, CardShelf>());
  return useCallback<CardListBuilder>(
    (listKey, items, options, decorate) => {
      const build = (item: MediaItem) => {
        const card = factory(item, options, seriesRatings);
        return decorate ? decorate(item, card) : card;
      };
      // Une raison, une étiquette ajoutée peut changer sans que le titre change : ces cartes-là se refont et se comparent.
      const recipe = decorate ? null : [factory, options.variant, options.subtitle, options.scope, options.badge];
      const next = stableCards(lists.current.get(listKey) ?? NO_SHELF, items, recipe, ratingWith(options, seriesRatings), build);
      lists.current.set(listKey, next);
      return cardsOf(next);
    },
    [factory, seriesRatings],
  );
}

export { paletteOfItem } from "./cardArtwork";
