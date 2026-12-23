//! Les PAGES du hors ligne des films : `/downloads` (les titres gardés, la file) ; `/offline/item/:id`
//! viendra (la fiche d'un titre gardé). Une route posée fait paraître le bouton des transferts de la
//! barre du haut.
mod bulk;
pub(crate) mod confirm;
mod disk;
pub mod downloads;
mod mode;
pub(crate) mod parts;
mod rate;
mod row;
mod series_row;
mod thumb;

use gpui::{App, AppContext};
use tentacle_gpui_kit::route;

pub fn init(cx: &mut App) {
    route::register(cx, "/downloads", |_, _, _, cx| {
        cx.new(downloads::DownloadsPage::new).into()
    });
}
