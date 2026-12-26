/**
 * TRANSITION — un `JellyfinClient` qui parle à Jellyfin LUI-MÊME au lieu du
 * mandataire `<serveur>/api/jellyfin` : session directe, ou session avec un
 * serveur Tentacle dont le CŒUR a trouvé Jellyfin joignable d'ici. Ce fichier
 * ne décide pas de la route — il applique celle du cœur
 * (`core/jellyfinRoute.ts`). Les chemins sont les mêmes ; il porte les rares
 * choses que le mandataire faisait en passant, et que le client fait donc seul :
 *
 * - l'authentification : `Authorization: MediaBrowser … Token="…"` et `ApiKey`
 *   (`directAuth.ts`), les seules formes que Jellyfin 12 garde — le mandataire,
 *   lui, lit `X-Emby-*` / `api_key` et les traduit ;
 * - les bibliothèques : films, séries et mélangées seulement — la règle du
 *   mandataire (`apps/backend/…/jellyfinProxy/libraryViews.ts`), recopiée ;
 * - les planches trickplay : la route de Jellyfin, pas celle du mandataire.
 *
 * Tout cela s'en ira quand les requêtes de la bibliothèque et de la lecture
 * passeront par le cœur, qui choisit sa route (`jellyfin/client.rs`).
 */

import { isRelayBase } from "../core/jellyfinRoute";
import { withDirectApiKey } from "./directAuth";
import { buildTrickplayTileUrl } from "./trickplayUrl";
import { buildQuery } from "./types";

export { isTentacleProxy } from "../core/jellyfinRoute";

const SUPPORTED_COLLECTION_TYPES: ReadonlySet<string> = new Set(["movies", "tvshows"]);
const LIBRARY_VIEWS_PATH = /^\/(Users\/[^/?]+\/Views|UserViews)(\?|$)/i;

/** La route qui liste les bibliothèques d'un compte (ancienne et nouvelle forme). */
export function isLibraryViewsPath(path: string): boolean {
  return LIBRARY_VIEWS_PATH.test(path);
}

interface RawLibraryView {
  Type?: unknown;
  CollectionType?: unknown;
}

/** Une bibliothèque que Tentacle sait montrer : films, séries, ou les deux mélangés (un vrai dossier sans type). */
export function isSupportedLibrary(view: RawLibraryView): boolean {
  const type = typeof view.CollectionType === "string" ? view.CollectionType.toLowerCase() : "";
  if (SUPPORTED_COLLECTION_TYPES.has(type)) return true;
  return (type === "" || type === "mixed") && view.Type === "CollectionFolder";
}

/** La réponse des vues, réduite aux bibliothèques prises en charge ; toute autre réponse repart telle quelle. */
export function keepSupportedLibraries<T>(body: T): T {
  if (body === null || typeof body !== "object") return body;
  const views = (body as { Items?: unknown }).Items;
  if (!Array.isArray(views)) return body;
  const kept = views.filter((view): view is RawLibraryView => view !== null && typeof view === "object" && isSupportedLibrary(view));
  return kept.length === views.length ? body : ({ ...body, Items: kept, TotalRecordCount: kept.length } as T);
}

/**
 * Le jeton d'une adresse fabriquée pour le mandataire (`api_key`), remis sous
 * `ApiKey` quand elle part chez Jellyfin lui-même. Les règles qui fabriquent
 * ces adresses (`urlBuilder.ts`) sont portées à l'identique dans le cœur : on
 * ne les touche pas, on adapte leur résultat ici.
 */
export function directMediaUrl(baseUrl: string, url: string, token: string | null): string {
  return token && !isRelayBase(baseUrl) && /[?&]api_key=/i.test(url) ? withDirectApiKey(url, token) : url;
}

/**
 * L'adresse d'une planche trickplay pour CE client : celle du mandataire
 * Tentacle (`buildTrickplayTileUrl`), ou — session directe — la route de
 * Jellyfin lui-même, `/Videos/{id}/Trickplay/{largeur}/{index}.jpg`.
 */
export function trickplayTileUrlFor(
  baseUrl: string,
  accessToken: string | null,
  itemId: string,
  mediaSourceId: string,
  width: number,
  tileIndex: number,
): string {
  if (isRelayBase(baseUrl)) return buildTrickplayTileUrl(baseUrl, accessToken, itemId, mediaSourceId, width, tileIndex);
  const params: Record<string, string> = { MediaSourceId: mediaSourceId };
  if (accessToken) params.ApiKey = accessToken;
  return `${baseUrl}/Videos/${itemId}/Trickplay/${width}/${tileIndex}.jpg?${buildQuery(params)}`;
}
