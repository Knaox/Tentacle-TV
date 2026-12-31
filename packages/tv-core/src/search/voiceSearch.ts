/**
 * La recherche DICTÉE hors du champ de saisie : le système (Apple TV, appui
 * bref sur le micro de la Siri Remote) ou le module de l'app (Android TV)
 * remet une phrase, n'importe où dans l'app. Où mène-t-elle ? Module pur :
 * l'âge de la phrase et l'écran affiché arrivent en paramètres.
 *
 * Une phrase n'ouvre la recherche que depuis un écran où l'on REGARDE. « Qui
 * regarde ? », un code PIN, le jumelage, la première configuration : elle
 * attend, elle ne contourne jamais une porte. Trop vieille, elle s'oublie.
 */

/** Au-delà, une phrase qui attendait (l'app démarrait, un profil se choisissait) n'est plus une demande. */
export const VOICE_QUERY_TTL_MS = 60_000;

/** Les écrans d'où une phrase dictée ouvre la recherche. Un écran nouveau attend tant qu'il n'est pas ici. */
const OPENS_SEARCH: ReadonlySet<string> = new Set([
  "Home", "Recommendations", "Library", "Watchlist", "Favorites", "Requests", "Settings",
  "MediaDetail", "SearchBrowse", "Player", "Trailer",
]);

export type VoiceQueryStep =
  /** La recherche est à l'écran : elle prend la phrase. */
  | "deliver"
  /** Ouvrir la recherche, qui la prendra. */
  | "openSearch"
  /** Un écran qui ne se quitte pas ainsi, ou pas encore d'écran : la garder. */
  | "wait"
  /** Vide ou trop vieille. */
  | "drop";

export function voiceQueryStep({ query, ageMs, route }: { query: string; ageMs: number; route: string | null }): VoiceQueryStep {
  if (query === "" || ageMs > VOICE_QUERY_TTL_MS) return "drop";
  if (route === "Search") return "deliver";
  return route !== null && OPENS_SEARCH.has(route) ? "openSearch" : "wait";
}

/**
 * La phrase telle qu'on l'aurait tapée : la dictée ponctue (« Le voyage de
 * Chihiro. »), une recherche non. Seule la fin se retire : « Mr. Robot »,
 * « Wall-E » et « Qui a tué… » restent entiers au milieu. Une phrase faite de
 * ponctuation seule reste telle quelle.
 */
export function spokenQuery(text: string): string {
  const spoken = text.replace(/\s+/g, " ").trim();
  return spoken.replace(/[\s.,;:!?…。、]+$/u, "") || spoken;
}
