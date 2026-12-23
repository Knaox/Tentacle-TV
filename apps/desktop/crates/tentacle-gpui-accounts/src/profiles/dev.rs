//! LE BANC de « Qui regarde ? » : `/dev/who?count=8` — une famille inventée, pour voir l'écran d'un à
//! vingt profils sans serveur (noms très longs, écritures non latines, sans photo, bloqué, déconnecté).
//! `photos=<dossier>` : des portraits de ce dossier. Rien ne s'ouvre : aucun compte n'est derrière.
use gpui::{App, AppContext, SharedString};
use tentacle_gpui_kit::images::file_url;
use tentacle_gpui_kit::route::{self, Chrome};
use tentacle_gpui_kit::theme;

use super::entry::Entry;
use super::model::{Listing, Tile};
use super::ops::Mode;
use super::screen::WhoIsWatching;

const NAMES: [&str; 8] = [
    "Nora",
    "Malo",
    "Inès",
    "Théo",
    "Mamie",
    "Jean-Christophe",
    "ليلى",
    "Knaoxtest2",
];
const PORTRAITS: [&str; 8] = [
    "minuit",
    "bambou",
    "huit",
    "frankie",
    "pleinelune",
    "goupil",
    "licorne",
    "bip",
];
const STOPS: [[u32; 2]; 4] = [
    [0x007C_3AED, 0x00DB_2777],
    [0x000E_7490, 0x0022_C55E],
    [0x00B4_5309, 0x00F5_9E0B],
    [0x001D_4ED8, 0x0006_B6D4],
];

/// `pictured` : combien de profils ont leur photo (les autres montrent leur initiale).
fn tile(index: usize, photos: Option<&str>, pictured: usize) -> Tile {
    let photo = photos.filter(|_| index < pictured).map(|dir| {
        let name = PORTRAITS[index % PORTRAITS.len()];
        file_url(&std::path::Path::new(dir).join(format!("{name}.webp")))
    });
    let caption: Option<SharedString> = match index {
        4 => Some("Invitée".into()),
        5 => Some("Bloqué jusqu'à 21:40".into()),
        7 => Some("Se reconnecter".into()),
        _ => None,
    };
    Tile {
        id: format!("dev-{index}"),
        name: NAMES[index % NAMES.len()].to_owned(),
        stops: STOPS[index % STOPS.len()].map(theme::hex),
        photo,
        needs_pin: index == 0 || index == 5,
        has_pin: index == 0,
        rest_caption: caption.clone(),
        current: false,
        locked: index == 5,
        caption,
        account: None,
        guest: index == 4,
        signed_out: index == 7,
    }
}

pub(super) fn register(cx: &mut App) {
    route::register_with(cx, "/dev/who", Chrome::Bare, |route, _, window, cx| {
        let number = |name: &str, or: usize| {
            route
                .query_value(name)
                .and_then(|value| value.parse::<usize>().ok())
                .unwrap_or(or)
        };
        let count = number("count", 5).min(20);
        let photos = route.query_value("photos");
        let listing = Listing {
            tiles: (0..count)
                .map(|index| tile(index, photos, number("pictured", count)))
                .collect(),
            stay: route.query_value("stay").map(|stay| stay == "1"),
            manager: Some("dev-0".to_owned()),
            wanted_at_launch: true,
            ..Listing::default()
        };
        crate::auth::enter_gate(cx);
        cx.new(|cx| WhoIsWatching::new(Mode::Direct, Entry::Fresh(listing), window, cx))
            .into()
    });
}
