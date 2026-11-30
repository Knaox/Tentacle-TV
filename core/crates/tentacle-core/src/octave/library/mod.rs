//! La BIBLIOTHÈQUE musicale telle que Jellyfin la tient, mise à la forme du
//! contrat d'Octave (`MusicTrack`, `MusicAlbum`, `MusicArtist`,
//! `MusicPlaylist`) — les règles pures que le serveur Tentacle applique
//! aujourd'hui (`apps/backend/src/music/`), portées à l'identique pour que le
//! mode direct rende EXACTEMENT les mêmes objets :
//!
//! - `mapping` : un élément de Jellyfin → une ligne (`jellyfin/itemMapping.ts`) ;
//! - `to_music` : une ligne → le modèle du contrat (`model/toMusic.ts`,
//!   `view/playlistViews.ts` › `toPlaylist`) ;
//! - `playlist_order` : l'ordre d'une playlist Jellyfin, réécrit par la fin
//!   (`playlists/playlistOrder.ts`) ;
//! - `paging` : curseurs et bornes des pages (`view/viewContext.ts`).
//!
//! ⚠️ Les champs de musique d'un élément (`Album`, `AlbumId`, `ArtistItems`,
//! `AlbumArtists`, `AlbumPrimaryImageTag`, `PlaylistItemId`…) ne sont pas dans
//! `crate::jellyfin::models::MediaItem` : l'élément est lu ici champ par
//! champ, comme le fait le serveur (`JfItem`), en attendant qu'ils y entrent.

pub mod mapping;
pub mod mosaic;
pub mod paging;
pub mod playlist_order;
pub mod to_music;

#[cfg(test)]
mod tests;

/// Sans tirets, en minuscules : Jellyfin rend les identifiants sous les deux formes.
pub fn normalize_id(id: &str) -> String {
    id.replace('-', "").to_lowercase()
}

/// Un identifiant Jellyfin plausible (il voyage dans des URL).
pub fn is_jellyfin_id(id: &str) -> bool {
    (32..=36).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
}
