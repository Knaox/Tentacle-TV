/**
 * Les titres À LA DEMANDE d'un compte — mis dans Ma liste, ou aimés, et pas encore sur le serveur —, rendus avec de
 * quoi dessiner leur carte (capacité `watchlist.pendingTitles`) :
 *
 *   GET /api/watchlist/pending/titles?lang=fr   ceux de Ma liste
 *   GET /api/likes/pending/titles?lang=fr       ceux que le compte aime
 *
 * Du dernier gardé au plus ancien. 503 `{ error: "rights-unavailable" }` : le serveur ne peut pas encore juger des droits
 * du compte (il démarre) — à redemander, ce n'est pas une liste vide. `/pending`, lui, ne rend toujours que les clés (« movie:603 ») : les clients livrés le
 * lisent. Où en est la demande d'un titre n'est pas ici : c'est à l'extension qui sait demander de le dire (`titles`).
 *
 * MIROIR : recopié octet pour octet dans `apps/backend/src/watchlist/` (`pendingTitlesMirror.test.ts`). Aucun import.
 */
export interface PendingTitle {
  /** La clé TMDB : « movie:603 », « tv:1399 ». */
  key: string;
  mediaType: "movie" | "tv";
  tmdbId: number;
  /** Son nom, dans la langue demandée quand TMDB l'a ; `null` : le serveur ne connaît pas encore ce titre. */
  title: string | null;
  year: number | null;
  /** Chemins d'image TMDB (« /abc.jpg »). */
  posterPath: string | null;
  backdropPath: string | null;
  voteAverage: number | null;
  /** Les genres, dans la langue demandée. */
  genres: string[];
  /** La durée d'un film ; `null` pour une série. */
  runtimeMinutes: number | null;
  /** Le jour où le compte l'a gardé (millisecondes UTC). */
  addedAt: number;
}

export interface PendingTitles {
  titles: PendingTitle[];
}
