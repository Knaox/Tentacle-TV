//! La GALERIE des photos de profil (`AvatarGalleryDialog.tsx`) : « Importer une photo » en tête,
//! puis la troupe des 36 personnages, collection par collection (l'ordre, les collections, les
//! tempéraments viennent du moteur — `accounts/avatars`). Désigner un personnage le présente au
//! pied ; « Choisir … » — ou un second clic — l'envoie comme photo Jellyfin du compte, exactement
//! comme une photo importée (`accounts/avatarUpload`). Avec ou sans serveur : aucune capacité.
mod assets;
mod foot;
mod gallery;
pub mod invite;
mod tile;
mod view;

use gpui::AppContext;
use tentacle_gpui_kit::components::modal;

pub use gallery::{Gallery, GalleryMode};

/// Ouvre la galerie par-dessus tout (une modale de 880).
pub fn open(mode: GalleryMode, cx: &mut gpui::App) {
    modal::open(cx, 880.0, move |window, cx| {
        cx.new(|cx| Gallery::new(mode, window, cx)).into()
    });
}
