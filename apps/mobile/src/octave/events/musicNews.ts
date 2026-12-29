/**
 * Octave mobile — CE QUE RELISENT LES PAGES encore lues en TypeScript, quand le moteur dit que la musique a changé
 * (`freshness/stale`, `core/…/freshness/music.rs`) : une playlist touchée au bureau, un titre arrivé, une extension coupée. Le
 * moteur entend le canal du serveur, réunit les rafales et rattrape une coupure ; ici, on ne fait que traduire ses SUJETS dans
 * les clés de l'ancien cache (`["music", …]`). Une page passée à `useCoreQuery` n'a pas besoin de ce fichier : il s'éteint avec
 * la dernière. PUR.
 */
import type { FreshnessSubject } from "@tentacle-tv/core/generated/FreshnessSubject";

export interface MusicNews {
  about: readonly FreshnessSubject[];
  /** De quoi exactement : des playlists, des listes ; `null` : tout ce dont parle `about`. */
  names: readonly string[] | null;
  /** Un geste d'ici : la page qui l'a fait le montre déjà. */
  here: boolean;
}

/** La copie rangée d'un ordre : le tri d'une liste, une playlist, les rubriques. */
export type IdleOrderPage = { kind: "prefs"; key: string } | { kind: "playlist"; id: string } | { kind: "shelves" };

export interface MusicRereads {
  /** Les réponses à relire, par début de clé. */
  keys: (readonly unknown[])[];
  /** Les pages d'ordre à relire même rangées, sans personne pour les montrer : hors ligne, une playlist gardée s'ouvre dans son dernier ordre. */
  pages: IdleOrderPage[];
}

const scope = (...names: string[]) => names.map((name) => ["music", name] as const);
/** Ce que l'annonce nomme, sinon tout ce qui en parle (`musicKeys`, api-client). */
const named = (what: string, names: readonly string[] | null) => names?.map((name) => ["music", what, name] as const) ?? scope(what);

/** La liste des extensions actives de l'app : elle dit s'il y a de la musique ailleurs. */
const PLUGINS = [["plugins", "active"]] as const;

/** Ce qui vient d'ailleurs dit ce que la bibliothèque a : reconnu de nouveau quand elle change, sans rien redemander à l'extension. */
const ELSEWHERE = scope("external", "external-search", "mood");

type Reread = (names: readonly string[] | null) => MusicRereads;
const reread = (keys: (readonly unknown[])[], pages: IdleOrderPage[] = []): MusicRereads => ({ keys, pages });

const REREADS: Partial<Record<FreshnessSubject, Reread>> = {
  extensions: () => reread([...PLUGINS]),
  musicLibrary: () => reread([...scope("status", "search", "albums", "album", "artists", "artist", "home", "liked", "by-mbid", "shelves", "playlist"), ...ELSEWHERE]),
  musicLikes: () => reread(scope("liked")),
  musicPlaylists: (names) => reread(
    [...named("playlist", names), ...scope("playlists", "home", "shelves")],
    names?.map((id) => ({ kind: "playlist", id })),
  ),
  musicPending: () => reread([...scope("pending"), ...ELSEWHERE]),
  musicShelves: () => reread(scope("shelves"), [{ kind: "shelves" }]),
  musicOrders: (names) => reread(named("list-prefs", names), names?.map((key) => ({ kind: "prefs", key }))),
  musicEnrich: (names) => reread(named("enrich", names)),
};

export function rereadsOf({ about, names, here }: MusicNews): MusicRereads {
  if (here) return reread([]);
  const all = about.map((subject) => REREADS[subject]?.(names) ?? reread([]));
  // Deux sujets relisent la même chose : une fois.
  const keys = new Map(all.flatMap((one) => one.keys).map((key) => [key.join("\u0000"), key]));
  return reread([...keys.values()], all.flatMap((one) => one.pages));
}
