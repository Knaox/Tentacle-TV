/**
 * Octave — les SUGGESTIONS de titres (vague 4M) : la LECTURE CONTINUE (capacité `music.suggestions`) et « ENRICHIR »
 * une playlist (capacité `music.enrich`).
 *
 * Le SERVEUR décide : il prend des graines (la file, la playlist), écarte ce qui est déjà là, et rend des titres
 * LISIBLES. Sans extension, la bibliothèque seule, selon les goûts du compte (ses écoutes, ses cœurs, les artistes et
 * les genres des graines). Une extension peut se déclarer FOURNISSEUR de suggestions (`music.recommend` de son
 * manifeste, `pluginMusicContract.ts`) : ses titres hors bibliothèque se mêlent aux autres et se lisent comme tout
 * titre d'extension. Le cœur ne nomme aucune extension.
 *
 * Un titre suggéré n'est JAMAIS écrit dans une playlist de Jellyfin par ces routes, et ne se garde pas hors ligne —
 * sauf une suggestion d'Enrichir que le serveur dit `keepOffline` (assez d'écoutes complètes).
 *
 * MIROIR : recopié octet pour octet dans `apps/backend/src/music/contract/` (contractMirror.test.ts). Les noms de
 * champs traversent le réseau : ils ne se renomment jamais, ils s'ajoutent.
 */

import { parseTrackKey } from "./musicKeys";
import type { Mbid, MusicTrack } from "./musicTypes";

export const MUSIC_SUGGESTION_ROUTES = {
  /** POST `MusicSuggestionsRequest` → `MusicSuggestionsResponse` — la suite d'une file (capacité `music.suggestions`). */
  suggestions: "/api/music/suggestions",
  /** GET → `MusicEnrichState` ; PUT `MusicEnrichToggle` → `MusicEnrichState` (capacité `music.enrich`). */
  enrich: "/api/music/playlists/:id/enrich",
  /** POST → `MusicEnrichState` — « Autres suggestions » : un nouveau tirage. */
  enrichRefresh: "/api/music/playlists/:id/enrich/refresh",
  /** DELETE → `MusicEnrichState` — la suggestion quitte la liste (le compte l'a ajoutée à la playlist). */
  enrichSuggestion: "/api/music/playlists/:id/enrich/suggestions/:suggestionId",
  /** POST → `MusicEnrichState` — « Ne plus proposer » : elle quitte la liste et son titre n'est plus jamais suggéré au compte. */
  enrichBlock: "/api/music/playlists/:id/enrich/suggestions/:suggestionId/block",
} as const;

/** Combien de titres une file demande à la fois (« 5 titres, puis 5 autres »). */
export const SUGGESTION_BATCH = 5;
export const SUGGESTION_COUNT_MAX = 20;
/** Au plus de graines et d'exclusions par demande ; au-delà, le client garde les plus RÉCENTES. */
export const SUGGESTION_SEEDS_MAX = 50;
export const SUGGESTION_EXCLUDE_MAX = 2000;
/** Une playlist enrichie porte au plus ce nombre de suggestions (une pour cinq titres, trois au moins). */
export const ENRICH_SUGGESTIONS_MAX = 30;
export const ENRICH_SUGGESTIONS_MIN = 3;
export const ENRICH_RATIO = 5;

/* ── Lecture continue ─────────────────────────────────────────────────── */

/**
 * `POST /api/music/suggestions` — la suite d'une file qui se termine, répétition coupée.
 * Les clés sont celles des titres (`MusicTrack.key` : `jf:<id>` ou `ext:<pluginId>:<externalId>`).
 */
export interface MusicSuggestionsRequest {
  /** Ce qui donne le ton : les titres de la file (hors titres suggérés), les plus récemment joués EN DERNIER. */
  seeds: string[];
  /** À ne jamais rendre : toute la file, et tout ce qui a déjà été suggéré dans la séance (joué ou passé). */
  exclude?: string[];
  /** 1 à `SUGGESTION_COUNT_MAX` ; absent : `SUGGESTION_BATCH`. */
  count?: number;
  /** La playlist d'où vient la file, s'il y en a une : TOUS ses titres sont écartés, même ceux que la file n'a pas. */
  playlistId?: string;
}

export interface MusicSuggestionsResponse {
  /** Au plus `count` titres lisibles, dans l'ordre où les enfiler. VIDE : rien à proposer — la lecture s'arrête. */
  tracks: MusicTrack[];
  /** Combien viennent de la bibliothèque, combien d'une extension (journal, bancs). */
  library: number;
  external: number;
}

/** La demande validée et bornée ; `null` si elle n'a pas la forme (400 `invalid_input`). */
export function parseSuggestionsRequest(raw: unknown): Required<Omit<MusicSuggestionsRequest, "playlistId">> & { playlistId: string | null } | null {
  if (!raw || typeof raw !== "object") return null;
  const body = raw as Record<string, unknown>;
  const seeds = readTrackKeys(body.seeds, SUGGESTION_SEEDS_MAX);
  const exclude = body.exclude === undefined ? [] : readTrackKeys(body.exclude, SUGGESTION_EXCLUDE_MAX);
  if (!seeds || !exclude) return null;
  let count = SUGGESTION_BATCH;
  if (body.count !== undefined) {
    if (typeof body.count !== "number" || !Number.isInteger(body.count) || body.count < 1) return null;
    count = Math.min(body.count, SUGGESTION_COUNT_MAX);
  }
  let playlistId: string | null = null;
  if (body.playlistId !== undefined && body.playlistId !== null) {
    if (typeof body.playlistId !== "string" || !/^[A-Za-z0-9-]{1,64}$/.test(body.playlistId)) return null;
    playlistId = body.playlistId;
  }
  return { seeds, exclude, count, playlistId };
}

/** Des clés de titres bien formées, sans doublon ; au-delà de `max`, les DERNIÈRES (les plus récentes). `null` : pas une liste de clés. */
function readTrackKeys(value: unknown, max: number): string[] | null {
  if (!Array.isArray(value)) return null;
  const keys: string[] = [];
  const seen = new Set<string>();
  for (const item of value) {
    if (typeof item !== "string" || item.length > 300 || parseTrackKey(item) === null) return null;
    if (!seen.has(item)) {
      seen.add(item);
      keys.push(item);
    }
  }
  return keys.length > max ? keys.slice(keys.length - max) : keys;
}

/* ── Enrichir ─────────────────────────────────────────────────────────── */

/** `PUT /api/music/playlists/:id/enrich`. */
export interface MusicEnrichToggle {
  enabled: boolean;
}

/** Un titre suggéré dans une playlist enrichie. Il n'est PAS dans la playlist de Jellyfin. */
export interface MusicEnrichSuggestion {
  /** Stable tant que la suggestion vit (elle garde sa place d'un affichage à l'autre). */
  id: string;
  track: MusicTrack;
  /**
   * Sa place : juste APRÈS le premier titre de la playlist dont la clé (`MusicTrack.key`) est celle-ci ; `null` :
   * tout en haut. Une ancre que le client ne trouve pas (titre retiré à l'instant) : à la fin. Plusieurs suggestions
   * sur la même ancre gardent l'ordre de `suggestions`.
   */
  after: string | null;
  /** Les écoutes COMPLÈTES de ce titre par le compte (le compteur de sa source : Jellyfin, ou l'extension). */
  plays: number;
  /**
   * Vrai : assez d'écoutes complètes (`keepAfterPlays`) — une playlist gardée hors ligne garde AUSSI ce titre.
   * Faux : il ne se transfère pas. Une fois vrai, il le reste tant que la suggestion vit.
   */
  keepOffline: boolean;
}

/** L'état d'Enrichir d'UNE playlist pour UN compte (bureau, mobile et web lisent le même). */
export interface MusicEnrichState {
  playlistId: string;
  /**
   * Une extension fournit des suggestions à ce compte : la bascule s'affiche. FAUX : ni bascule ni suggestion,
   * quel que soit `enabled` (aucune extension, extension coupée, compte sans droit).
   */
  offered: boolean;
  enabled: boolean;
  /** Un tirage est en cours (activation, « Autres suggestions ») : `music:enrich` annoncera sa fin — relire alors. */
  preparing: boolean;
  /** Vide si `enabled` ou `offered` est faux. */
  suggestions: MusicEnrichSuggestion[];
  /** À partir de combien d'écoutes complètes une suggestion se garde hors ligne avec la playlist ; `null` : jamais. */
  keepAfterPlays: number | null;
}

/** L'état d'un serveur ou d'un compte à qui rien n'est offert. */
export function enrichNotOffered(playlistId: string): MusicEnrichState {
  return { playlistId, offered: false, enabled: false, preparing: false, suggestions: [], keepAfterPlays: null };
}

/** Combien de suggestions pour une playlist de `trackCount` titres : une pour cinq, de 3 à 30 ; aucune pour une playlist vide. */
export function enrichSuggestionCount(trackCount: number): number {
  if (!Number.isFinite(trackCount) || trackCount <= 0) return 0;
  return Math.max(ENRICH_SUGGESTIONS_MIN, Math.min(ENRICH_SUGGESTIONS_MAX, Math.round(trackCount / ENRICH_RATIO)));
}

/** Une ligne d'une playlist enrichie : une entrée de la playlist, ou une suggestion intercalée. */
export type EnrichedRow<E> = { kind: "entry"; entry: E } | { kind: "suggestion"; suggestion: MusicEnrichSuggestion };

/**
 * La playlist AFFICHÉE : ses entrées, dans l'ordre où le client les montre, et les suggestions à leur place
 * (`MusicEnrichSuggestion.after`). La même règle sur les trois clients — le bureau la porte dans son moteur.
 */
export function placeEnrichSuggestions<E>(entries: readonly E[], keyOf: (entry: E) => string, suggestions: readonly MusicEnrichSuggestion[]): EnrichedRow<E>[] {
  const firstIndex = new Map<string, number>();
  entries.forEach((entry, index) => {
    const key = keyOf(entry);
    if (!firstIndex.has(key)) firstIndex.set(key, index);
  });
  const top: MusicEnrichSuggestion[] = [];
  const end: MusicEnrichSuggestion[] = [];
  const afterIndex = new Map<number, MusicEnrichSuggestion[]>();
  for (const suggestion of suggestions) {
    if (suggestion.after === null) {
      top.push(suggestion);
      continue;
    }
    const index = firstIndex.get(suggestion.after);
    if (index === undefined) {
      end.push(suggestion);
      continue;
    }
    const list = afterIndex.get(index);
    if (list) list.push(suggestion);
    else afterIndex.set(index, [suggestion]);
  }
  const rows: EnrichedRow<E>[] = top.map((suggestion) => ({ kind: "suggestion", suggestion }));
  entries.forEach((entry, index) => {
    rows.push({ kind: "entry", entry });
    for (const suggestion of afterIndex.get(index) ?? []) rows.push({ kind: "suggestion", suggestion });
  });
  for (const suggestion of end) rows.push({ kind: "suggestion", suggestion });
  return rows;
}

/* ── Le fournisseur de suggestions (contribution d'une extension) ─────── */

/**
 * Une graine décrite à un fournisseur : un titre de la bibliothèque (`externalId` nul — il se reconnaît par ses
 * noms et ses MBID), ou un titre que CE fournisseur a donné (`externalId` : son identifiant à lui).
 */
export interface ExternalRecommendSeed {
  externalId: string | null;
  title: string;
  artists: { name: string; mbid: Mbid | null }[];
  albumTitle: string | null;
  durationMs: number | null;
  recording: Mbid | null;
}

/** `POST <recommend>` — relayé par le CŒUR au nom du compte (en-têtes du relais), jamais appelé par un client. */
export interface ExternalRecommendRequest {
  /** `continue` : la suite d'une file ; `enrich` : des titres à intercaler dans une playlist. */
  purpose: "continue" | "enrich";
  /** Les plus récentes EN DERNIER ; 50 au plus. Vide : les goûts que le fournisseur connaît du compte, ou rien. */
  seeds: ExternalRecommendSeed[];
  /** Ses identifiants à NE PAS rendre (déjà dans la file, déjà proposés) ; 2 000 au plus. */
  exclude: string[];
  /** Combien en rendre au plus (1 à 60) : le cœur en demande plus qu'il n'en garde. */
  count: number;
}

export interface ExternalRecommendResponse {
  /**
   * Des titres HORS bibliothèque, LISIBLES (ni `unavailable`, ni `playable: "no"` — le cœur écarte les autres),
   * les meilleurs d'abord. Le cœur retire ceux que la bibliothèque du compte a déjà, et ceux des exclusions.
   */
  tracks: MusicTrack[];
}

/** `POST <recommend>/plays` — les écoutes complètes du compte pour des titres du fournisseur (100 au plus). */
export interface ExternalRecommendPlaysRequest {
  ids: string[];
}

export interface ExternalRecommendPlaysResponse {
  /** Écoutes COMPLÈTES par identifiant externe, d'après le compteur que le fournisseur tient déjà ; absent : 0. */
  plays: Record<string, number>;
  /**
   * Le seuil du fournisseur (son réglage d'administration) : à partir de combien d'écoutes complètes un titre
   * suggéré se garde hors ligne avec sa playlist. `null` : jamais.
   */
  keepAfterPlays: number | null;
}

export const RECOMMEND_SEEDS_MAX = 50;
export const RECOMMEND_EXCLUDE_MAX = 2000;
export const RECOMMEND_COUNT_MAX = 60;
export const RECOMMEND_PLAYS_MAX = 100;

/** La réponse d'un fournisseur, validée : des titres à la forme d'un `MusicTrack` hors bibliothèque, lisibles, une clé une fois. */
export function readRecommendedTracks(raw: unknown, pluginId: string, max = RECOMMEND_COUNT_MAX): MusicTrack[] {
  const list = raw && typeof raw === "object" && Array.isArray((raw as Record<string, unknown>).tracks) ? ((raw as { tracks: unknown[] }).tracks) : [];
  const out: MusicTrack[] = [];
  const seen = new Set<string>();
  for (const item of list) {
    if (out.length >= max) break;
    if (!item || typeof item !== "object") continue;
    const track = item as MusicTrack;
    if (typeof track.key !== "string" || typeof track.title !== "string" || track.title.length === 0 || !Array.isArray(track.artists)) continue;
    const parsed = parseTrackKey(track.key);
    // Un fournisseur ne rend que SES titres : la clé et la référence disent la même extension.
    if (!parsed || parsed.kind !== "external" || parsed.ref.pluginId !== pluginId) continue;
    if (!track.external || track.external.pluginId !== pluginId || track.external.id !== parsed.ref.id) continue;
    if (track.unavailable || track.playable === "no") continue;
    if (seen.has(track.key)) continue;
    seen.add(track.key);
    out.push(track);
  }
  return out;
}

/** La réponse de `<recommend>/plays`, validée : des entiers ≥ 0, un seuil entier ≥ 1 ou `null`. */
export function readRecommendPlays(raw: unknown): ExternalRecommendPlaysResponse {
  const body = raw && typeof raw === "object" ? (raw as Record<string, unknown>) : {};
  const plays: Record<string, number> = {};
  if (body.plays && typeof body.plays === "object") {
    for (const [id, value] of Object.entries(body.plays as Record<string, unknown>)) {
      if (typeof value === "number" && Number.isInteger(value) && value >= 0 && id.length <= 200) plays[id] = value;
    }
  }
  const threshold = body.keepAfterPlays;
  return { plays, keepAfterPlays: typeof threshold === "number" && Number.isInteger(threshold) && threshold >= 1 ? threshold : null };
}
