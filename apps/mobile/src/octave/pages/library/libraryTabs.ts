/** Octave mobile — les rayons de la bibliothèque, dans l'adresse (`?tab=`) : les playlists d'abord, l'adresse nue. */
export type LibraryTab = "playlists" | "albums" | "artists";

export const LIBRARY_TABS: readonly LibraryTab[] = ["playlists", "albums", "artists"];

/** Le rayon d'une adresse ; inconnu ou absent : les playlists. */
export const libraryTabOf = (value: string | string[] | undefined): LibraryTab => LIBRARY_TABS.find((tab) => tab === [value].flat()[0]) ?? "playlists";

/** Le `?tab=` à écrire ; rien pour le premier rayon. */
export const libraryTabParam = (tab: LibraryTab): LibraryTab | undefined => (tab === "playlists" ? undefined : tab);
