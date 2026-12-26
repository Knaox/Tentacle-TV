//! Ce que « Qui regarde ? » montre : la vue du MOTEUR (`family/whoBoard` : profils de la Famille ou
//! comptes de l'appareil, profil en cours, cadenas, légendes, « Gérer », « Annuler »), aux couleurs et
//! aux mots de l'app. Rien n'est décidé ici.
use gpui::{Rgba, SharedString};
use tentacle_client::{WhoBoard, WhoCaption, WhoTile};
use tentacle_gpui_kit::{t, theme};

use super::clock::clock_time;

/// Une tuile, prête à dessiner.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    pub id: String,
    pub name: String,
    /// Les deux arrêts du dégradé de sa couleur (135°).
    pub stops: [Rgba; 2],
    pub photo: Option<String>,
    /// Le choisir demande un code (le cadenas de la tuile).
    pub needs_pin: bool,
    /// Un code protège ce profil (même en cours).
    pub has_pin: bool,
    pub current: bool,
    /// Bloqué (trop d'essais) : grisé, sa légende en rouge.
    pub locked: bool,
    pub caption: Option<SharedString>,
    /// Un INVITÉ de la Famille (sa séance n'a pas l'aide).
    pub guest: bool,
    /// En direct : déconnecté de CET appareil (ou jamais connecté ici) — grisé ; le choisir mène à
    /// sa connexion, jamais à sa session (F-20).
    pub signed_out: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Listing {
    pub tiles: Vec<Tile>,
    /// La case « Ne plus proposer à la prochaine ouverture » ; `None` : pas de case.
    pub stay: Option<bool>,
    /// Le profil qui gère la Famille depuis cet écran (`manageTarget`) : SON profil.
    pub manager: Option<String>,
    /// On vient d'un profil ouvert : « Annuler » y retourne.
    pub can_cancel: bool,
}

/// `#rrggbb` → couleur ; une valeur illisible : la teinte franche du thème.
pub fn stop_color(text: &str) -> Rgba {
    let digits = text.trim_start_matches('#');
    match (digits.len(), u32::from_str_radix(digits, 16)) {
        (6, Ok(value)) => theme::hex(value),
        _ => theme::palette().accent,
    }
}

/// Une légende du moteur, en mots (son heure à celle de l'appareil).
fn said(caption: &WhoCaption) -> SharedString {
    t!(caption.key, time = clock_time(caption.until_ms)).into()
}

pub fn tile_of(tile: &WhoTile) -> Tile {
    Tile {
        id: tile.id.clone(),
        name: tile.name.clone(),
        stops: [stop_color(&tile.color_stops[0]), stop_color(&tile.color_stops[1])],
        photo: tile.photo_url.clone(),
        needs_pin: tile.needs_pin,
        has_pin: tile.has_pin,
        current: tile.current,
        locked: tile.locked,
        caption: tile.caption.as_ref().map(said),
        guest: tile.kind == "guest",
        signed_out: tile.signed_out,
    }
}

pub fn listing_of(board: &WhoBoard) -> Listing {
    Listing {
        tiles: board.tiles.iter().map(tile_of).collect(),
        stay: board.stay,
        manager: board.manager.clone(),
        can_cancel: board.can_cancel,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_color_stop_reads_its_hex_and_falls_back_on_the_accent() {
        assert_eq!(stop_color("#a16207"), theme::hex(0xA16207));
        assert_eq!(stop_color("pas une couleur"), theme::palette().accent);
    }

    #[test]
    fn a_caption_of_the_engine_is_said_in_words() {
        let caption = |key, until_ms| WhoCaption { key, until_ms };
        assert_eq!(
            said(&caption("profilePicker:current", None)),
            t!("profilePicker:current")
        );
        let locked = said(&caption("profilePicker:lockedUntil", Some(0)));
        assert_eq!(locked, t!("profilePicker:lockedUntil", time = clock_time(Some(0))));
    }
}
