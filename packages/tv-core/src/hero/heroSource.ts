import { isHeroMode, type HeroMode } from "@tentacle-tv/shared";
import { HERO_MAX_ITEMS } from "./heroShown";

/**
 * D'OÙ VIENNENT les titres du héros de l'accueil : le mode que le compte a
 * choisi et que le SERVEUR garde (`/api/preferences/home-layout` ›
 * `heroMode`, `heroFixedItemId`) — le même que le web, le bureau et le
 * mobile (`useHomeHero` de chacun), aux mêmes règles :
 *
 * - `resume` : les visionnages à reprendre, sinon la sélection du serveur ;
 * - `random` : la sélection du serveur ;
 * - `fixed` : le titre choisi ;
 * - `reco` : un tirage de « Pour vous » ; `recoMovies` / `recoSeries` : les
 *   films / séries les mieux recommandés, dans l'ordre servi (sur la TV : les
 *   titres EN bibliothèque seulement — rien à demander à trois mètres).
 *
 * Un mode qui n'a rien à montrer (titre fixe disparu, « Pour vous » vide)
 * retombe sur `resume` : jamais un héros vide. Ce que le mode attend se
 * DIT (`null`) : l'accueil ne se montre pas avec un héros qui sauterait
 * ensuite. Au-delà de `HERO_SOURCE_WAIT_MS`, l'attente cesse (`waitedOut`) :
 * une recommandation lente cède la place à la reprise.
 *
 * Ce repli est PROVISOIRE (`heroStep`) : il cède la place dès que la source
 * choisie arrive, tant que personne n'a touché la télécommande ; ensuite rien ne
 * saute sous les yeux, et c'est au prochain passage. Et il est rare : les derniers
 * titres montrés pour ce choix sont GARDÉS sur l'appareil (`heroKept.ts`), ils
 * s'affichent tout de suite et se renouvellent au passage suivant. Un choix neuf
 * (un autre mode, un autre titre fixe) a sa propre attente (`heroWaitMs`) :
 * jusque-là, ce qui était montré reste.
 *
 * La source elle-même vit aussi dans le moteur (`library/home/hero.rs`,
 * `reco_hero.rs`) ; il répond d'un bloc et n'a donc ni attente ni repli
 * provisoire.
 * Module pur.
 */

/** La liste fermée de shared (`hero/heroModes.ts`). */
export type { HeroMode };
export type HeroSource = "resume" | "featured" | "fixed" | "reco";

/** L'attente bornée d'une source lente (la page de recommandations, le titre fixe). */
export const HERO_SOURCE_WAIT_MS = 2_500;

/** Chaque source : `undefined` tant qu'elle n'a pas répondu. */
export interface HeroInputs<T> {
  resume: readonly T[] | undefined;
  featured: readonly T[] | undefined;
  /** Le titre fixe ; `null` : aucun, ou introuvable. */
  fixed: T | null | undefined;
  /** Les titres de « Pour vous » déjà tirés et résolus. */
  reco: readonly T[] | undefined;
}

export interface HeroSourceOptions {
  /** L'attente bornée est échue : une source lente vaut « rien ». */
  waitedOut?: boolean;
}

function itemsOf<T>(source: HeroSource, inputs: HeroInputs<T>): readonly T[] {
  switch (source) {
    case "resume":
      return inputs.resume ?? [];
    case "featured":
      return inputs.featured ?? [];
    case "fixed":
      return inputs.fixed ? [inputs.fixed] : [];
    case "reco":
      return inputs.reco ?? [];
  }
}

/**
 * Les reprises que la scène montre : TOUTES, dès que l'une a une image. La bande
 * a remplacé la rangée « Reprendre » : un titre sans image qu'on en écarterait ne
 * se trouverait plus nulle part. Aucune n'a d'image : aucune reprise, la scène
 * prend une autre source, et la rangée revient (`homeRows`).
 */
export function heroResumesFrom<T>(resume: readonly T[] | undefined, hasImage: (item: T) => boolean): readonly T[] | undefined {
  return !resume || resume.some(hasImage) ? resume : [];
}

/** Le repli de tout mode : la reprise, sinon la sélection du serveur. */
function fallbackOf<T>(inputs: HeroInputs<T>): HeroSource | null {
  if (inputs.resume === undefined) return null;
  if (inputs.resume.length > 0) return "resume";
  return inputs.featured === undefined ? null : "featured";
}

/**
 * La source du héros pour `mode` ; `null` : elle n'est pas encore connue (le
 * mode lui-même, `null`, ou ce qu'il attend).
 */
export function heroSourceFor<T>(mode: HeroMode | null, inputs: HeroInputs<T>, options: HeroSourceOptions = {}): HeroSource | null {
  if (mode === null) return null;
  const { waitedOut = false } = options;
  switch (mode) {
    case "random":
      return inputs.featured === undefined ? null : "featured";
    case "fixed":
      if (inputs.fixed) return "fixed";
      return inputs.fixed === undefined && !waitedOut ? null : fallbackOf(inputs);
    case "reco":
    case "recoMovies":
    case "recoSeries":
      if (inputs.reco && inputs.reco.length > 0) return "reco";
      return inputs.reco === undefined && !waitedOut ? null : fallbackOf(inputs);
    case "resume":
      return fallbackOf(inputs);
  }
}

/** Ce que le compte a choisi, en une clé : un autre titre fixe est un autre choix. */
export function heroChoiceOf(mode: HeroMode | null, fixedId?: string | null): string | null {
  return mode === "fixed" ? `fixed:${fixedId ?? ""}` : mode;
}

/** Ce qu'il reste à attendre d'un choix. Le premier compte depuis l'ouverture de la page ; un choix fait ensuite a son attente entière. */
export function heroWaitMs(first: boolean, sinceOpenedMs: number): number {
  return first ? Math.max(0, HERO_SOURCE_WAIT_MS - sinceOpenedMs) : HERO_SOURCE_WAIT_MS;
}

/** Ce que la scène montre : le choix, d'où viennent ses titres, et lesquels. */
export interface HeroStand<T> {
  choice: string;
  source: HeroSource;
  items: readonly T[];
  /** Les titres gardés d'une autre fois, pas encore renouvelés. */
  kept?: boolean;
}

export interface HeroStepInput<T> {
  /** `null` : pas encore lu. */
  mode: HeroMode | null;
  choice: string | null;
  inputs: HeroInputs<T>;
  /** Les titres gardés sur l'appareil pour CE choix ; vide : aucun. */
  remembered?: readonly T[];
  /** L'attente de CE choix est échue. */
  waitedOut: boolean;
  /** L'accueil est à l'écran. */
  watched: boolean;
  /** Une touche a été pressée depuis qu'il y est : plus rien ne change sous les yeux. */
  touched: boolean;
}

/** La source d'un mode : toute autre est un repli. */
export function heroOwnSource(mode: HeroMode): HeroSource {
  return mode === "resume" ? "resume" : mode === "random" ? "featured" : mode === "fixed" ? "fixed" : "reco";
}

/**
 * Le pas suivant de la scène, d'après ce qu'elle montre (`stand`).
 * - Hors de l'écran, elle prend la source du choix dès qu'elle a répondu.
 * - À l'écran, un repli cède la place aux titres du choix tant qu'aucune touche n'a été
 *   pressée ; des titres du choix, eux, ne changent plus, même gardés d'une autre fois.
 *   Un choix fait pendant qu'on regarde se suit dès que ses titres sont là.
 * - Tant que rien n'est décidé, ce qui était montré reste : jamais un vide entre deux.
 */
export function heroStep<T>(
  stand: HeroStand<T> | null,
  { mode, choice, inputs, remembered = [], waitedOut, watched, touched }: HeroStepInput<T>,
): HeroStand<T> | null {
  if (mode === null || choice === null) return null;
  const own = heroOwnSource(mode);
  const at = (source: HeroSource): HeroStand<T> => ({ choice, source, items: heroItemsFrom(source, inputs) });
  const answered = heroSourceFor(mode, inputs);
  const recalled: HeroStand<T> | null = remembered.length > 0 ? { choice, source: own, items: remembered, kept: true } : null;
  const late = waitedOut ? heroSourceFor(mode, inputs, { waitedOut }) : null;
  const next = answered ? at(answered) : recalled ?? (late && at(late));
  if (!stand || stand.items.length === 0) return next;

  const same = stand.choice === choice;
  const live = !stand.kept && itemsOf(stand.source, inputs).length > 0;
  /** Ce qu'elle montrait, tenu à jour ; `named` : à qui il répond désormais. */
  const stay = (named: string): HeroStand<T> => (live ? { choice: named, source: stand.source, items: heroItemsFrom(stand.source, inputs) } : { ...stand, choice: named });
  if (next === null) return stay(stand.choice);
  if (!watched || !(live || stand.kept)) return next;
  const mine = next.source === own;
  if (same) return stand.source !== own && mine && !touched ? next : stay(choice);
  // Un autre choix, sous les yeux : ses titres, ou l'attente de ses titres — jamais un repli pour un autre.
  return mine || answered ? next : stay(waitedOut ? choice : stand.choice);
}

/**
 * Les titres de « Pour vous » que la bannière peut montrer. La rangée se compose de
 * tout ce qui existe : avec une extension de demande, elle peut n'avoir AUCUN titre de
 * la bibliothèque, et le héros retombait sur la reprise — le réglage semblait sans
 * effet. « Dans votre bibliothèque », au même goût, prend alors sa place. C'est la
 * règle du moteur (`reco_hero.rs`, `reco_hero_picks`) ; `pick` : son tirage.
 */
export function heroRecoPicks<R extends { key: string }, T>(rows: readonly R[] | undefined, pick: (rows: readonly R[]) => T[]): T[] {
  const picks = pick(rows ?? []);
  if (picks.length > 0) return picks;
  const library = rows?.find((row) => row.key === "inLibrary");
  return library ? pick([{ ...library, key: "forYou" }, ...(rows ?? []).filter((row) => row.key !== "forYou")]) : picks;
}

/**
 * Les titres de la source. Les reprises, TOUTES : la bande a remplacé leur rangée,
 * la sixième n'est nulle part ailleurs sur l'Accueil. Les autres sources sont une
 * mise en avant : `HERO_MAX_ITEMS` au plus.
 */
export function heroItemsFrom<T>(source: HeroSource | null, inputs: HeroInputs<T>): T[] {
  if (!source) return [];
  const items = itemsOf(source, inputs);
  return source === "resume" ? [...items] : items.slice(0, HERO_MAX_ITEMS);
}

/** Le mode lu du serveur ; une mise en page illisible ou en échec : `resume`, comme le web. */
export function heroModeOf(layout: { heroMode?: string } | undefined, failed: boolean): HeroMode | null {
  const mode = layout?.heroMode;
  if (isHeroMode(mode)) return mode;
  return layout || failed ? "resume" : null;
}
