/**
 * Les derniers titres du bandeau, GARDÉS sur l'appareil, profil par profil : le choix
 * du compte (« Pour vous », un titre fixe, au hasard…) s'affiche dès l'ouverture,
 * même si le serveur met dix secondes à répondre (`heroStep`, `remembered`). Une
 * reprise ne se garde pas : son avancement serait faux.
 *
 * Une valeur courte : le stockage de l'Apple TV est petit. Module pur.
 */
import { HERO_MAX_ITEMS } from "./heroShown";

/** Traversée par une chaîne : ne jamais la renommer. */
export const HERO_KEPT_STORAGE_KEY = "tentacle_tv_hero_kept";
/** Au plus tant de profils : les derniers servis. */
export const HERO_KEPT_PROFILES = 6;
const OVERVIEW_MAX = 400;

/** Ce que la scène lit d'un titre : rien d'autre ne se garde. */
const FIELDS = [
  "Id", "Name", "Type", "SeriesId", "SeriesName", "ParentIndexNumber", "IndexNumber", "ProductionYear", "Genres", "RunTimeTicks",
  "CommunityRating", "ImageTags", "BackdropImageTags", "ParentBackdropItemId", "ParentBackdropImageTags", "ImageBlurHashes", "ChildCount",
] as const;

/** `R` : la recommandation derrière chaque titre (sa raison) ; aucune pour les autres modes. */
export interface KeptHero<T, R> {
  choice: string;
  items: T[];
  recos: R[];
}

type Shelf = Record<string, KeptHero<{ Id: string }, unknown>>;

function shelfOf(raw: string | null | undefined): Shelf {
  try {
    const parsed: unknown = raw ? JSON.parse(raw) : null;
    return parsed && typeof parsed === "object" && !Array.isArray(parsed) ? (parsed as Shelf) : {};
  } catch {
    return {};
  }
}

/** Ce choix a-t-il des titres à garder ? */
export function heroKeeps(choice: string | null): choice is string {
  return choice !== null && choice !== "resume";
}

/** Les titres gardés de ce profil POUR ce choix ; un autre choix, ou une valeur illisible : rien. */
export function readKeptHero<T, R>(raw: string | null | undefined, userId: string | null | undefined, choice: string | null): KeptHero<T, R> | null {
  if (!userId || !heroKeeps(choice)) return null;
  const kept = shelfOf(raw)[userId];
  if (kept?.choice !== choice || !Array.isArray(kept.items) || !kept.items.every((item) => typeof item?.Id === "string")) return null;
  return { choice, items: kept.items as unknown as T[], recos: Array.isArray(kept.recos) ? (kept.recos as R[]) : [] };
}

/** La valeur à écrire, ce profil en dernier. */
export function writeKeptHero<T extends { Id: string; Overview?: string }, R>(raw: string | null | undefined, userId: string, hero: { choice: string; items: readonly T[]; recos: readonly R[] }): string {
  const others = Object.entries(shelfOf(raw)).filter(([id]) => id !== userId).slice(-(HERO_KEPT_PROFILES - 1));
  const items = hero.items.slice(0, HERO_MAX_ITEMS).map((item) => {
    const slim: Record<string, unknown> = {};
    for (const field of FIELDS) {
      const value = (item as Record<string, unknown>)[field];
      if (value !== undefined && value !== null) slim[field] = value;
    }
    if (item.Overview) slim.Overview = item.Overview.slice(0, OVERVIEW_MAX);
    return slim;
  });
  return JSON.stringify(Object.fromEntries([...others, [userId, { choice: hero.choice, items, recos: hero.recos }]]));
}
