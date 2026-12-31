/**
 * Octave mobile — ce que la bibliothèque a DÉJÀ parmi ce qui est montré d'ailleurs. Le moteur l'a reconnu en rendant la liste
 * (`octave/rows/owned.rs`), et mis à sa place dans une page comme dans une recherche ; ici, on lit la pastille d'un album.
 * Les attentes d'une playlist, elles, arrivent déjà reconnues avec sa page (`octave.listPage`).
 */
import type { MusicAlbum } from "@tentacle-tv/shared/music";

/** `full` : l'album de la bibliothèque ; `partial` : celui d'ailleurs, dont une partie est déjà là. */
export type AlbumOwnership = "full" | "partial";

/** Un album, et sa pastille. */
export const ownershipOf = (album: MusicAlbum): AlbumOwnership | null => (album as MusicAlbum & { ownership?: AlbumOwnership }).ownership ?? null;
