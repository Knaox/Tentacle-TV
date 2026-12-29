/**
 * Octave (mobile) — les ADRESSES de ses pages : les fichiers d'`app/octave/`, et rien d'autre. Un album ou un artiste s'y
 * désigne par son identifiant Jellyfin, sinon par sa clé `ext:<extension>:<id>`. Elles servent de liens
 * (`tentacle://octave/…`) : elles ne se renomment jamais, et sont celles du moteur (`octave.modePath`, `octavePaths.test.ts`).
 */

export const OCTAVE_BASE_PATH = "/octave";

const page = (segment: string) => (id: string): string => `${OCTAVE_BASE_PATH}/${segment}/${encodeURIComponent(id)}`;

export const octavePaths = {
  home: OCTAVE_BASE_PATH,
  search: `${OCTAVE_BASE_PATH}/search`,
  library: `${OCTAVE_BASE_PATH}/library`,
  liked: `${OCTAVE_BASE_PATH}/liked`,
  playlists: `${OCTAVE_BASE_PATH}/playlists`,
  /** Un lien partagé vers l'app. */
  import: `${OCTAVE_BASE_PATH}/import`,
  /** « Sur cet appareil ». */
  device: `${OCTAVE_BASE_PATH}/device`,
  settings: `${OCTAVE_BASE_PATH}/settings`,
  profiles: `${OCTAVE_BASE_PATH}/profiles`,
  account: `${OCTAVE_BASE_PATH}/account`,
  playlist: page("playlist"),
  /** Une playlist d'une extension, par sa clé. */
  externalPlaylist: page("mix"),
  mood: page("mood"),
  /** Un mix de l'accueil, par son identifiant du jour. */
  homeMix: page("home-mix"),
  album: page("album"),
  artist: page("artist"),
};

/** Où mène un album ou un artiste ; `null` : nulle part. */
export function entityTarget({ jellyfinId, external }: { jellyfinId: string | null; external?: { pluginId: string; id: string } | null }): string | null {
  return jellyfinId || (external ? `ext:${external.pluginId}:${external.id}` : null);
}

export type OctaveTab = "home" | "search" | "library" | "offline";

export const OCTAVE_TAB_ROOTS: Readonly<Record<OctaveTab, string>> = {
  home: octavePaths.home, search: octavePaths.search, library: octavePaths.library, offline: octavePaths.device,
};

/** Les pages qui allument un onglet ; une autre (album, artiste, réglages…) garde celui d'où l'on vient. */
const TAB_OF: Readonly<Record<string, OctaveTab>> = {
  "": "home", search: "search", device: "offline", library: "library", liked: "library", playlists: "library", playlist: "library",
};

/** Le chemin sans sa question ni sa barre finale. */
const bare = (path: string): string => path.replace(/[?#].*$/, "").replace(/(.)\/$/, "$1");

export function octaveTabOf(path: string, previous: OctaveTab = "home"): OctaveTab {
  const [root, first, segment = ""] = bare(path).split("/");
  return root === "" && `/${first}` === OCTAVE_BASE_PATH ? (TAB_OF[segment] ?? previous) : previous;
}

/** La racine d'un onglet, pas une page empilée dessus. */
export const isOctaveTabRoot = (path: string): boolean => Object.values(OCTAVE_TAB_ROOTS).includes(bare(path));
