//! Comptes : connexion, « Qui regarde ? », PIN, Famille, photos de profil, réglages, aide.
//!
//! Session `comptes` (vague 4). Une vue seulement : toute donnée et toute règle passent par
//! `tentacle-client` (`ask(Intent) → Answer`).
mod auth;
mod avatars;
mod connect;
mod family_invite;
mod guard;
mod help;
mod paint;
mod pair;
mod profiles;
mod settings;
mod text;
mod wake;
mod whats_new;

use gpui::AppContext;
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::route::{self, Chrome};

/// Branche la crate dans l'app (routes, raccourcis, globaux) : appelée une fois par le binaire.
pub fn init(cx: &mut gpui::App) {
    guard::install(cx);
    whats_new::install(cx);
    family_invite::install(cx);
    // Seules dans la fenêtre, comme sur le web (hors de l'`AppLayout`).
    route::register_with(cx, "/login", Chrome::Bare, |_, _, window, cx| {
        cx.new(|cx| connect::LoginPage::new(window, cx)).into()
    });
    profiles::register(cx);
    // Les Réglages d'Octave demandent la langue de l'interface et le corps « Profils » (zone `octave`).
    settings::provide_language(cx);
    profiles::octave_slot::provide(cx);
    // « Changer de profil » du menu du compte (`useProfileMenuItems.tsx`) : une famille d'au moins
    // deux profils qui le permet, lue en ligne (l'offre de la session), avec serveur ET en direct.
    bar::provide_when(
        cx,
        BarAction::SwitchProfile,
        |cx| profiles::offer::current(cx).is_some_and(|offer| offer.can_switch),
        |_, window, cx| profiles::open_switch(window, cx),
    );
    // « Changer la photo de profil » du menu du compte : la galerie.
    bar::provide(cx, BarAction::ChangePhoto, |_, _, cx| {
        avatars::open(avatars::GalleryMode::Change, cx)
    });
    settings::register(cx);
    help::register(cx);
    // « Jumeler votre TV » (REC-12) : avec un serveur, son code ; en direct, Quick Connect.
    pair::register(cx);
    route::register_with(cx, "/register", Chrome::Bare, |route, _, window, cx| {
        let invite = route.query_value("invite").map(str::to_owned);
        cx.new(|cx| connect::RegisterPage::new(invite, window, cx)).into()
    });
}
