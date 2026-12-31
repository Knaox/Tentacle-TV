import type { MediaItem } from "@tentacle-tv/shared";
import type { CardModel } from "../../redesign/cards/cardTypes";
import { sameCard } from "./sameCard";

/**
 * Les cartes DÉJÀ CONSTRUITES, gardées tant que leur titre vit : le même titre (le
 * même objet, la même note) avec la même recette rend la même carte, d'où que la
 * question vienne — une page de titres de plus, une rangée qui revient sous la
 * flèche, une page rouverte. Construire une carte coûte une milliseconde à la puce
 * d'un Mac, dix à celle d'une télé : une rangée remontée en refaisait vingt-quatre.
 *
 * La recette est tout ce dont une carte dépend hors de son titre ; elle se compare
 * par identité, ce qu'elle porte est donc partagé entre les rangées (`keepLast`).
 */
export type CardRecipe = readonly unknown[];

interface BuiltCard {
  recipe: CardRecipe;
  rating: number | null;
  card: CardModel;
}
/** Une étagère par forme : le même titre a sa vignette et son affiche. */
const SHELVES = { landscape: new WeakMap<MediaItem, BuiltCard>(), poster: new WeakMap<MediaItem, BuiltCard>() };

const sameRecipe = (a: CardRecipe, b: CardRecipe) => a.length === b.length && a.every((part, i) => part === b[i]);

/** Garde la dernière valeur, tant que ses entrées sont les mêmes : la même pour toutes les rangées d'une page. */
export function keepLast<A extends readonly unknown[], R>(make: (...args: A) => R): (...args: A) => R {
  let last: { args: A; value: R } | null = null;
  return (...args) => {
    if (!last || !sameRecipe(last.args, args)) last = { args, value: make(...args) };
    return last.value;
  };
}

/**
 * Les cartes d'une liste, en reprenant l'objet précédent de chaque titre qui n'a pas changé. `recipe` nulle : tout
 * se refait, et se compare. Un titre en double ne garde que sa première carte.
 */
export function stableCards({ previous, items, shelf, recipe, ratingOf, build }: {
  previous: ReadonlyMap<string, CardModel>;
  items: readonly MediaItem[] | null | undefined;
  shelf: keyof typeof SHELVES;
  recipe: CardRecipe | null;
  /** La note d'une série absente de la tuile arrive après la carte : elle la refait seule. */
  ratingOf: (item: MediaItem) => number | null;
  build: (item: MediaItem) => CardModel;
}): Map<string, CardModel> {
  const next = new Map<string, CardModel>();
  const built = SHELVES[shelf];
  for (const item of items ?? []) {
    if (!item?.Id || next.has(item.Id)) continue;
    const rating = recipe ? ratingOf(item) : null;
    const known = recipe ? built.get(item) : undefined;
    if (recipe && known && known.rating === rating && sameRecipe(known.recipe, recipe)) {
      next.set(item.Id, known.card);
      continue;
    }
    const fresh = build(item);
    const old = previous.get(item.Id);
    const card = old && sameCard(old, fresh) ? old : fresh;
    if (recipe) built.set(item, { recipe, rating, card });
    next.set(item.Id, card);
  }
  return next;
}
