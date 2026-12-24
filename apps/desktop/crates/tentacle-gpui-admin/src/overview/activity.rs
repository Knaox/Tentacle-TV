//! L'activité de la vue d'ensemble : les quatre chiffres (comptes, tickets, invitations, mises à jour), les
//! trois états (Jellyfin, la base, le serveur Tentacle) — chacun mène à sa page — et les « Raccourcis ».
//! Les chiffres viennent du moteur (`admin.activity`), déjà résumés.
use gpui::{
    App, Div, ElementId, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, Window,
    div, prelude::FluentBuilder, px,
};
use tentacle_client::{AdminActivity, AdminOverview, AdminServiceHealth};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::{Icon, i18n, route, t, theme};

use crate::kit::{self, Tone};
use crate::pan;
use crate::screen::{narrow, room};
use crate::tile::{TileTone, stat_tile, state_tile};

/// « a · b » des fragments présents ; rien : `None`.
fn joined(parts: &[Option<String>]) -> Option<String> {
    let parts: Vec<&str> = parts.iter().flatten().map(String::as_str).collect();
    (!parts.is_empty()).then(|| parts.join(" · "))
}

/// Un panneau qui mène à sa page.
fn linked(id: &'static str, path: &'static str, content: Div) -> impl IntoElement {
    div()
        .id(ElementId::from(id))
        .relative()
        .children(tentacle_gpui_kit::bench::probe(id))
        .min_w_0()
        .rounded(px(18.0))
        .cursor_pointer()
        .hover(|style| style.opacity(0.88))
        .child(content)
        .on_click(move |_, _, cx: &mut App| route::navigate(path, cx))
}

fn warning_if(yes: bool) -> TileTone {
    if yes { TileTone::Warning } else { TileTone::Default }
}

/// Les quatre chiffres.
pub(super) fn tiles(activity: Option<&AdminActivity>, window: &Window) -> Div {
    let loading = activity.is_none();
    let count = if narrow(window) { 2 } else { 4 };
    let width = (room(window) - pan::BETWEEN * (f32::from(count) - 1.0)) / f32::from(count);
    let unavailable = || Some(t!("admin:homeUnavailable"));
    let accounts = activity.and_then(|a| a.accounts.as_ref());
    let allowed = activity.and_then(|a| a.downloads.as_ref());
    let accounts_tile = stat_tile(
        "tile-accounts",
        t!("admin:homeAccountsLabel"),
        accounts.map(|a| a.total.to_string()),
        accounts.map_or_else(unavailable, |a| {
            joined(&[
                Some(t!("admin:homeAccountsAdmins", count = a.admins)),
                (a.disabled > 0).then(|| t!("admin:homeAccountsDisabled", count = a.disabled)),
                allowed.map(|d| t!("mueAdmin:overview.downloads", count = d.allowed)),
            ])
        }),
        TileTone::Default,
        loading,
        width,
    );
    let open = activity.and_then(|a| a.tickets_open);
    let in_progress = activity.and_then(|a| a.tickets_in_progress).unwrap_or(0.0);
    let tickets_tile = stat_tile(
        "tile-tickets",
        t!("mueAdmin:overview.tickets", count = open.unwrap_or(0.0)),
        open.map(|open| format!("{open}")),
        match open {
            None => unavailable(),
            Some(_) if in_progress > 0.0 => Some(t!("admin:homeTicketsInProgress", count = in_progress)),
            Some(0.0) => Some(t!("admin:homeTicketsNone")),
            Some(_) => Some(t!("mueAdmin:overview.ticketsWaiting")),
        },
        TileTone::Default,
        loading,
        width,
    );
    let invites = activity.and_then(|a| a.invites.as_ref());
    let invites_tile = stat_tile(
        "tile-invites",
        t!("mueAdmin:overview.invites", count = invites.map_or(0, |i| i.active)),
        invites.map(|i| i.active.to_string()),
        match invites {
            None => unavailable(),
            Some(i) if i.active > 0 => Some(t!("admin:homeInvitesSeats", count = i.seats_left)),
            Some(_) => Some(t!("admin:homeInvitesNone")),
        },
        TileTone::Default,
        loading,
        width,
    );
    let plugins = activity.and_then(|a| a.plugins.as_ref());
    let updates = plugins.and_then(|p| p.updates);
    let restart = plugins.is_some_and(|p| p.restart_required > 0);
    let plugins_tile = stat_tile(
        "tile-plugins",
        t!("mueAdmin:overview.updates", count = updates.unwrap_or(0)),
        updates.map(|updates| updates.to_string()),
        plugins.map_or_else(unavailable, |p| {
            joined(&[
                restart.then(|| t!("admin:homePluginsRestart")),
                Some(if p.updates.is_none() {
                    t!("admin:homePluginsCatalogError")
                } else {
                    t!("admin:homePluginsInstalled", count = p.installed)
                }),
            ])
        }),
        warning_if(restart || updates.is_some_and(|updates| updates > 0)),
        loading,
        width,
    );
    pan::columns(count)
        .child(linked("go-accounts", "/admin/users", accounts_tile))
        .child(linked("go-tickets", "/admin/tickets", tickets_tile))
        .child(linked("go-invites", "/admin/invites", invites_tile))
        .child(linked("go-plugins", "/admin/plugins", plugins_tile))
}

fn health_tag(health: Option<&AdminServiceHealth>) -> Div {
    let (tone, key) = match health.map(|health| health.state) {
        Some("connected") => (Tone::Success, "admin:homeStateConnected"),
        Some("error") => (Tone::Error, "admin:homeStateError"),
        Some("not_configured") => (Tone::Neutral, "admin:homeStateNotConfigured"),
        _ => (Tone::Neutral, "admin:homeStateUnknown"),
    };
    kit::pill(tone, t!(key), true)
}

/// Jellyfin, la base de données, le serveur Tentacle.
pub(super) fn states(activity: Option<&AdminActivity>, overview: &AdminOverview, window: &Window) -> Div {
    let health = activity.and_then(|activity| activity.health.as_ref());
    let known = activity.is_some();
    let version = |health: Option<&AdminServiceHealth>, jellyfin: bool| match health {
        Some(health) => health.version.clone().map(|version| {
            if jellyfin {
                t!("admin:homeVersion", version = version)
            } else {
                version
            }
        }),
        None if known => Some(t!("admin:homeHealthUnavailable")),
        None => None,
    };
    let jellyfin = health.map(|health| &health.jellyfin);
    let database = health.map(|health| &health.database);
    let server = overview
        .server_current
        .clone()
        .map(|current| t!("admin:homeVersion", version = current));
    let server_tag = super::server_card::state_tag(overview);
    pan::columns(if narrow(window) { 1 } else { 3 })
        .child(linked(
            "health-manage",
            "/admin/services",
            state_tile(
                t!("admin:homeJellyfin"),
                known.then(|| health_tag(jellyfin)),
                version(jellyfin, true),
            ),
        ))
        .child(linked(
            "health-database",
            "/admin/system",
            state_tile(
                t!("admin:homeDatabase"),
                known.then(|| health_tag(database)),
                version(database, false),
            ),
        ))
        .child(linked(
            "health-server",
            "/admin/system",
            state_tile(t!("adminOverview:serverTitle"), Some(server_tag), server),
        ))
}

/// « Raccourcis » : créer une invitation, jumeler un téléviseur, voir l'app comme un utilisateur.
pub(super) fn shortcuts(cx: &App) -> Div {
    let shortcut = |id: &'static str, glyph: Icon, label: String, path: &'static str| {
        Button::new(id, label)
            .size(ButtonSize::Small)
            .variant(ButtonVariant::Soft)
            .icon(glyph)
            .on_click(move |_, _, cx| route::navigate(path, cx))
    };
    pan::titled(t!("admin:homeShortcutsTitle")).child(
        div()
            .mt(px(8.0))
            .flex()
            .flex_wrap()
            .gap(px(8.0))
            .text_color(theme::palette().text_primary)
            .child(shortcut(
                "shortcut-invite",
                Icon::UserPlus,
                t!("admin:homeShortcutInvite"),
                "/admin/invites",
            ))
            // `/pair-device` (zone `comptes`) : proposé seulement s'il existe, comme dans la colonne.
            .when(route::knows("/pair-device", cx), |row| {
                row.child(shortcut(
                    "shortcut-pair",
                    Icon::Television,
                    // « Connexion rapide » quand le serveur l'offre (le moteur nomme l'entrée, H-8).
                    t!(i18n::pair_entry_key("admin:homeShortcutPair", cx)),
                    "/pair-device",
                ))
            })
            .child(shortcut(
                "shortcut-impersonate",
                Icon::Eye,
                t!("admin:homeShortcutImpersonate"),
                "/admin/users",
            )),
    )
}
