//! L'administration du serveur, toutes ses pages (`/admin/*`, `AdminLayout.tsx`).
//!
//! Session `ensemble` (vague 4). Une vue seulement : toute donnée et toute règle passent par
//! `tentacle-client` (`ask(Intent) → Answer`). Serveur Tentacle seulement, compte administrateur :
//! jamais en direct à Jellyfin (la référence n'y a pas d'administration), jamais une TV.

mod bandwidth;
mod confirm;
mod danger;
mod database;
mod downloads;
mod empty;
mod family;
mod form;
mod invites;
mod kit;
mod metadata;
mod migration;
mod notice;
mod overview;
mod people;
mod plugins;
mod remote;
mod screen;
mod services;
mod sessions;
mod sheet;
mod shell;
mod support;
mod switch;
mod system;
mod text;
mod tickets;
mod tile;
mod users;

use gpui::{App, AppContext};
use tentacle_gpui_kit::route::{self, Route};
use tentacle_gpui_kit::session;

pub use screen::AdminScreen;

/// Une fonction du REGISTRE du moteur (`Feature` / `Supply`) : rendue ici ou non ; `None` tant que le
/// registre n'a pas parlé (`settled`). Une fonction qu'il ne cite pas n'est pas rendue.
fn feature(cx: &App, key: &str) -> Option<bool> {
    let view = session::features(cx).filter(|view| view.settled)?;
    Some(view.features.iter().any(|state| state.key == key && state.available))
}

/// Le compte peut-il ouvrir l'administration ? Administrateur (`getUserInfo().isAdmin`), et la
/// fonction `account.administration` du registre (serveur Tentacle seul : D-25) — elle seule, jamais
/// le mode de la session (`None` : on ne sait pas encore, rien n'est décidé).
fn allowed(cx: &App) -> Option<bool> {
    let view = session::view(cx)?;
    Some(view.is_admin && feature(cx, "account.administration")?)
}

/// Branche la crate dans l'app (routes, raccourcis, globaux) : appelée une fois par le binaire.
pub fn init(cx: &mut App) {
    tickets::init(cx);
    // Un compte qui n'est pas administrateur (ou une session directe) : l'accueil (`<Navigate to="/" />`).
    route::add_guard(cx, |route: &Route, cx: &App| {
        let admin = route.path == "/admin" || route.path.starts_with("/admin/");
        let known = !matches!(session::status(cx), session::SessionStatus::Unknown);
        (admin && known && allowed(cx) == Some(false)).then(|| Route::from("/"))
    });
    // L'aide et ses tickets : la fonction `community.tickets` du registre (serveur seul) — en
    // direct, l'accueil.
    route::add_guard(cx, |route: &Route, cx: &App| {
        let absent = feature(cx, "community.tickets") == Some(false);
        (route.path == "/support" && absent).then(|| Route::from("/"))
    });
    // Le registre parle APRÈS la première image (ou change avec le compte) : les deux gardes se
    // rejouent alors — un `/admin` rouvert au lancement d'une session directe repart à l'accueil.
    let mut said = (None, None);
    session::observe_app(cx, move |cx| {
        let now = (allowed(cx), feature(cx, "community.tickets"));
        if now != said {
            said = now;
            cx.defer(|cx| {
                route::apply_guards(cx);
            });
        }
    });
    route::register(cx, "/admin", |_, _, window, cx| {
        cx.new(|cx| AdminScreen::new("overview", overview::page, window, cx))
            .into()
    });
    route::register(cx, "/support", |_, _, window, cx| support::page(window, cx));
    route::register(cx, "/admin/sessions", |_, _, window, cx| {
        cx.new(|cx| AdminScreen::new("sessions", sessions::page, window, cx))
            .into()
    });
    route::register(cx, "/admin/users", |_, _, window, cx| {
        cx.new(|cx| AdminScreen::new("users", users::page, window, cx)).into()
    });
    route::register(cx, "/admin/invites", |_, _, window, cx| {
        cx.new(|cx| AdminScreen::new("users", invites::page, window, cx)).into()
    });
    route::register(cx, "/admin/services", |_, _, window, cx| {
        cx.new(|cx| AdminScreen::new("services", services::page, window, cx))
            .into()
    });
    route::register(cx, "/admin/downloads", |_, _, window, cx| {
        cx.new(|cx| AdminScreen::new("downloads", downloads::page, window, cx))
            .into()
    });
    route::register(cx, "/admin/system", |_, _, window, cx| {
        cx.new(|cx| AdminScreen::new("system", system::page, window, cx)).into()
    });
    route::register(cx, "/admin/family", |_, _, window, cx| {
        cx.new(|cx| AdminScreen::new("family", family::page, window, cx)).into()
    });
    route::register(cx, "/admin/metadata", |_, _, window, cx| {
        cx.new(|cx| AdminScreen::new("metadata", metadata::page, window, cx))
            .into()
    });
    route::register(cx, "/admin/remote-access", |_, _, window, cx| {
        cx.new(|cx| AdminScreen::new("remote-access", remote::page, window, cx))
            .into()
    });
    route::register(cx, "/admin/plugins", |_, _, window, cx| {
        cx.new(|cx| AdminScreen::new("plugins", plugins::page, window, cx))
            .into()
    });
    // La page d'administration d'UNE extension (convention `/admin/plugins/<id>`) : la vue que le
    // pont des pages d'extension fabrique (prise du kit), dans ce cadre ; sans elle, la page des
    // plugins. Aucun nom d'extension ici : le chemin vient du manifeste.
    route::register(cx, "/admin/plugins/:pluginId", |route, _, window, cx| {
        let nav = route.path.clone();
        cx.new(|cx| {
            let build = move |window: &mut gpui::Window, cx: &mut App| {
                tentacle_gpui_kit::outlet::build("extension.page", &nav, window, cx)
                    .unwrap_or_else(|| plugins::page(window, cx))
            };
            AdminScreen::new("plugins", build, window, cx)
        })
        .into()
    });
    route::register(cx, "/admin/tickets", |_, _, window, cx| {
        cx.new(|cx| AdminScreen::new("tickets", tickets_page, window, cx))
            .into()
    });
}

/// « Tickets de support » (`AdminTicketsPage.tsx`) : le tableau sur TOUS les tickets.
fn tickets_page(window: &mut gpui::Window, cx: &mut App) -> gpui::AnyView {
    let board = tickets::board(true, window, cx);
    cx.new(|_| HeaderPage {
        header: || {
            kit::Header::new(tentacle_gpui_kit::t!("admin:supportTickets"))
                .description(tentacle_gpui_kit::t!("admin:ticketsDescription"))
        },
        content: board,
    })
    .into()
}

/// Une page faite d'un en-tête et d'une vue (le tableau des tickets…).
struct HeaderPage {
    header: fn() -> kit::Header,
    content: gpui::AnyView,
}

impl gpui::Render for HeaderPage {
    fn render(&mut self, _: &mut gpui::Window, _: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        use gpui::ParentElement;
        gpui::div().child((self.header)().render()).child(self.content.clone())
    }
}
