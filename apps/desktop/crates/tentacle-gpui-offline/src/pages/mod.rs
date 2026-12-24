//! LA PAGE « TÉLÉCHARGEMENTS » (`/downloads`) : en tête, ce qui arrive (`hero` : l'avancement de tout, sur l'image
//! du titre en route) et sa file (`cards`) ; dessous, ce qui est déjà là (`shelf` : les affiches, la place, la
//! sélection). Une route posée fait paraître la ligne des transferts dans la colonne.
mod cards;
pub(crate) mod confirm;
pub mod downloads;
pub(crate) mod empty;
mod hero;
mod mode;
pub(crate) mod parts;
mod pictures;
mod series_card;
mod shelf;
pub(crate) mod words;

use gpui::{App, AppContext};
use tentacle_gpui_kit::route;

pub fn init(cx: &mut App) {
    route::register(cx, "/downloads", |_, _, _, cx| {
        cx.new(downloads::DownloadsPage::new).into()
    });
}
