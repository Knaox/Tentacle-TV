//! Le MENU DU COMPTE, ouvert à droite du pied de la colonne. Il se comprend d'un regard (retour de Damien du
//! 24/12 : « c'est un peu le bordel ») parce que ses entrées sont rangées par question, jamais dix lignes
//! égales : QUI l'on est (le visage se change d'un clic), qui regarde (les profils, avec leur nom), OÙ l'on
//! va souvent (trois tuiles), CET APPAREIL, l'administration, puis, discrets, l'aide et ce qui raconte l'app.
//! La déconnexion est seule, en bas.
//!
//! Une entrée ne paraît que si sa page existe (`route::knows`), que la session sait la faire
//! (`feature_available` : le registre du moteur) et qu'un profil ouvert y a droit (`entries.rs`).
use gpui::{AnyElement, App, ClickEvent, Div, WeakEntity, Window, div, prelude::*, px};
use tentacle_gpui_kit::bar::{self, BarAction};
use tentacle_gpui_kit::components::{Switch, scroll_rows};
use tentacle_gpui_kit::focus::MenuFocus;
use tentacle_gpui_kit::glass::{self, GlassSpec, GlassSurface};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::paint::frost::Grade;
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{connectivity, i18n, route, session};

use crate::account_face::{Look, header};
use crate::account_menu_entries::Entries;
use crate::account_menu_rows::{Lines, danger_row, foot_link, row, tile};
use crate::column::Column;
use crate::nav_places;
use crate::queue_ring;

/// La largeur du menu (`.pop`), et la marge de ce qu'il porte.
pub(crate) const WIDTH: f32 = 380.0;
pub(crate) const PAD: f32 = 16.0;

/// Dans une fenêtre plus basse que lui, il défile.
const TALLEST: f32 = 760.0;

pub type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Ferme le menu puis va à l'adresse.
fn go(nav: &WeakEntity<Column>, address: &'static str) -> Click {
    let nav = nav.clone();
    Box::new(move |_, _, cx| {
        nav.update(cx, |nav, cx| nav.close_menu(cx)).ok();
        route::navigate(address, cx);
    })
}

/// Ferme le menu puis joue un geste fourni par une zone, ancré au rond du compte.
fn run(nav: &WeakEntity<Column>, action: BarAction) -> Click {
    let nav = nav.clone();
    Box::new(move |_, window, cx| {
        nav.update(cx, |nav, cx| nav.close_menu(cx)).ok();
        bar::run(action, nav_places::of("nav-avatar"), window, cx);
    })
}

/// « Déconnexion » : la confirmation (`account_sign_out`).
fn sign_out(nav: &WeakEntity<Column>) -> Click {
    let nav = nav.clone();
    Box::new(move |_, _, cx| {
        nav.update(cx, |nav, cx| nav.close_menu(cx)).ok();
        crate::account_sign_out::ask(cx);
    })
}

/// Le mode hors ligne, sans fermer le menu : on voit l'interrupteur changer.
fn toggle_offline(on: bool) -> Click {
    Box::new(move |_, window, cx| {
        if on {
            connectivity::set_manual(false, cx);
        } else {
            bar::run(BarAction::GoOffline, nav_places::of("nav-avatar"), window, cx);
        }
    })
}

/// L'en-tête : le compte (sa photo change par la galerie), ou le PROFIL ouvert sur l'appareil.
fn identity(nav: &WeakEntity<Column>, name: &str, cx: &App) -> Div {
    let photo = || Some(run(nav, BarAction::ChangePhoto));
    let Some(profile) = session::profile_session(cx) else {
        let admin = session::view(cx).is_some_and(|view| view.is_admin);
        let rank = admin.then(|| i18n::tr("mue:column.administrator"));
        return header(name, Look::of(cx), rank, photo());
    };
    let badge = if profile.guest {
        "profilePicker:session.guestBadge"
    } else {
        "profilePicker:session.memberBadge"
    };
    let photo = photo().filter(|_| profile.guest);
    header(&profile.name, Look::of(cx), Some(i18n::tr(badge)), photo)
}

/// Les trois pages qu'on ouvre souvent, côte à côte.
fn often(entries: &Entries, nav: &WeakEntity<Column>, rows: &Lines, cx: &App) -> Option<Div> {
    let mut tiles: Vec<AnyElement> = Vec::new();
    if entries.downloads {
        let queue = bar::queue(cx);
        let glyph = if queue.is_some() {
            Icon::DownloadSimpleFill
        } else {
            Icon::DownloadSimple
        };
        let label = i18n::tr("nav:downloads");
        let tile = tile("nav-account-on-device", glyph, label, go(nav, DOWNLOADS), rows);
        // Un lot en cours : son avancement, au coin.
        let ring = queue.map(|ratio| {
            div()
                .absolute()
                .top(px(9.0))
                .right(px(9.0))
                .size(px(18.0))
                .child(queue_ring::ring(ratio))
        });
        tiles.push(route::aimed(tile.children(ring), DOWNLOADS).into_any_element());
    }
    let mut page = |shown: bool, id, glyph, label: &str, address: &'static str| {
        if shown {
            let tile = tile(id, glyph, i18n::tr(label), go(nav, address), rows);
            tiles.push(route::aimed(tile, address).into_any_element());
        }
    };
    page(
        entries.stats,
        "nav-account-stats",
        Icon::ChartBar,
        "nav:stats",
        "/stats",
    );
    page(
        entries.settings,
        "nav-account-settings",
        Icon::SlidersHorizontal,
        "mue:account.settings",
        "/settings",
    );
    let line = div().flex().gap(px(8.0)).px(px(PAD)).children(tiles);
    (entries.downloads || entries.stats || entries.settings).then_some(line)
}

/// Où mène « Téléchargements ».
const DOWNLOADS: &str = "/downloads";

/// Cet appareil, puis l'administration.
fn device(entries: &Entries, nav: &WeakEntity<Column>, rows: &Lines, cx: &App) -> Vec<AnyElement> {
    let mut lines = Vec::new();
    if entries.pair {
        let label = i18n::tr(i18n::pair_entry_key("mue:account.connectTv", cx));
        let line = row("nav-account-pair", Icon::Devices, label, go(nav, "/pair-device"), rows);
        lines.push(line.into_any_element());
    }
    if let Some(on) = entries.offline {
        let label = i18n::tr("mue:account.offline");
        let line = row("nav-account-offline", Icon::WifiSlash, label, toggle_offline(on), rows);
        let switch = Switch::new("nav-account-offline-switch", on);
        lines.push(line.child(div().flex_1()).child(switch).into_any_element());
    }
    if entries.admin {
        let label = i18n::tr("nav:admin");
        let line = row("nav-account-admin", Icon::ShieldCheck, label, go(nav, "/admin"), rows);
        lines.push(route::aimed(line, "/admin").into_any_element());
    }
    lines
}

/// En bas, discrets : l'aide et ce qui raconte l'app.
fn about(entries: &Entries, nav: &WeakEntity<Column>, rows: &Lines) -> Div {
    let links = [
        (entries.help, "nav-account-help", "nav:help", "/support"),
        (entries.news, "nav-account-news", "appUpdate:whatsNew", "/whats-new"),
        (entries.about, "nav-account-about", "nav:about", "/about"),
    ];
    let links = links.into_iter().filter(|(shown, ..)| *shown);
    let links = links.map(|(_, id, label, address)| foot_link(id, i18n::tr(label), go(nav, address), rows));
    div().flex().gap(px(4.0)).px(px(PAD)).children(links)
}

/// Une assise de plus sous le texte : au-dessus d'une scène chargée, un logo vif se devinait au travers.
fn veil(tint: gpui::Rgba) -> Div {
    div().absolute().inset_0().bg(gpui::Rgba { a: 0.7, ..tint })
}

/// Un filet entre deux groupes.
fn rule() -> Div {
    div()
        .flex_none()
        .h(px(1.0))
        .mx(px(PAD + 8.0))
        .bg(theme::palette().border_subtle)
}

/// Le menu ouvert ; `None` sans session.
pub fn account_menu(nav: &WeakEntity<Column>, focus: &MenuFocus, window: &Window, cx: &App) -> Option<GlassSurface> {
    let rows = &Lines::new(focus, window);
    let view = session::view(cx)?;
    let p = theme::palette();
    let entries = Entries::of(&view, cx);
    let gap = rows.gap;
    let name = session::profile_session(cx).map_or(view.user_name.clone(), |profile| profile.name);
    let who = entries.switch.then(|| {
        crate::account_faces::section(
            &name,
            Look::of(cx),
            session::other_faces(cx),
            nav,
            run(nav, BarAction::SwitchProfile),
            focus,
        )
    });
    let device = device(&entries, nav, rows, cx);
    let out = danger_row(
        "nav-account-logout",
        Icon::SignOut,
        i18n::tr("nav:logout"),
        sign_out(nav),
        rows,
    );
    let lines = div()
        .flex()
        .flex_col()
        .gap(px(gap))
        .pb(px(12.0))
        .child(identity(nav, &view.user_name, cx))
        .children(who)
        .children(often(&entries, nav, rows, cx))
        .when(!device.is_empty(), |menu| {
            menu.child(div().flex().flex_col().children(device))
        })
        .child(rule())
        .child(about(&entries, nav, rows))
        .child(rule())
        .child(out);
    // Une surface de VERRE du kit.
    Some(
        glass::surface("nav.account-menu", GlassSpec::surface().radius(24.0))
            .relative()
            .w(px(WIDTH))
            .overflow_hidden()
            .plate(px(24.0), Grade::Deep)
            .shadow(theme::shadow_dropdown())
            .text_color(p.text_primary)
            .child(veil(p.glass_tint_strong))
            .child(scroll_rows("nav-account-rows", TALLEST, [lines]).flush()),
    )
}
