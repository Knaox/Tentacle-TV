//! Les RÉGLAGES (`/settings/*`) : le sommaire et sa recherche, le titre de la rubrique, ses panneaux.
//! Ce qui existe ICI, les portées et les anciennes adresses se lisent dans le catalogue du MOTEUR
//! (`accounts/settingsHere`) ; `placement.rs` dit où chaque réglage se pose.
mod appearance;
mod before_end;
mod before_end_fields;
mod catalog;
mod controls;
mod device_actions;
mod device_rows;
mod dialog;
mod docs;
mod extras;
mod family_card;
pub(crate) mod family_direct;
mod family_direct_gestures;
mod family_direct_view;
mod family_gestures;
mod family_locked;
mod family_rights;
mod family_roles;
mod family_rows;
mod family_view;
mod film_panel;
mod gesture;
mod group;
mod guest_dialog;
mod hero_rows;
mod home_rows;
mod home_rows_editor;
mod invite_dialog;
mod language;
mod libraries_dialog;
mod library_tracks;
mod line;
mod linked_rows;
mod octave_appearance;
mod octave_startup;
mod own_pin;
mod own_pin_line;
mod page;
mod parental;
mod passages;
mod password;
mod placement;
mod playback_preview;
mod playback_rows;
mod rail;
mod reco_rows;
mod results;
mod rows;
mod security_rows;
mod segmented;
mod setting_parts;
mod showcase;
mod still_watching;
mod theme_panel;
mod track_names;
mod up_next;
mod up_next_preview;
mod view;

use gpui::AppContext;
use tentacle_gpui_kit::route;

pub(crate) use device_rows::previews_on;
pub(crate) use family_card::{read_family, short_date};
pub(crate) use gesture::gesture;
pub(crate) use group::{panel_title, scope_badge};
pub(crate) use language::provide as provide_language;
pub(crate) use own_pin::refusal_text;

/// La fenêtre de SON code PIN, ouverte par la proposition de la connexion (`pin_suggest`).
pub(crate) fn open_own_pin_at_startup(closed: fn(&mut gpui::App), cx: &mut gpui::App) {
    own_pin::OwnPinDialog::open_at_startup(closed, cx);
}
pub use page::SettingsPage;
pub(crate) use security_rows::local_date;
pub(crate) use showcase::read_showcase;
pub(crate) use view::body_width;

pub fn register(cx: &mut gpui::App) {
    page::keep_ready(cx);
    route::on_prepare(cx, "/settings", |_, _, cx| page::prepare(cx));
    route::register(cx, "/settings", |_, _, window, cx| {
        cx.new(|cx| SettingsPage::new(None, window, cx)).into()
    });
    route::register(cx, "/settings/*", |_, params, window, cx| {
        let section = params
            .get("*")
            .and_then(|rest| rest.split('/').next())
            .map(str::to_owned);
        cx.new(|cx| SettingsPage::new(section.filter(|id| !id.is_empty()), window, cx))
            .into()
    });
}
