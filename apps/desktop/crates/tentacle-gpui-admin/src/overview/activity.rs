//! L'activité de la vue d'ensemble (`AdminHome.tsx`) : la carte « État du serveur » (`HealthCard` :
//! Jellyfin, base de données), les six tuiles (`OverviewTiles.tsx` : sessions, tickets, plugins,
//! comptes, invitations, téléchargements — chacune mène à sa page) et les « Raccourcis ». Les
//! chiffres viennent du moteur (`admin.activity`), déjà résumés.
use gpui::{
    App, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::{AdminActivity, AdminServiceHealth};
use tentacle_gpui_kit::components::{Button, ButtonVariant};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, i18n, icon, route, t};

use crate::kit::{self, Tone};
use crate::tile::{TileTone, stat_tile};

/// « a · b » des fragments présents (`joined`) ; rien : `None`.
fn joined(parts: &[Option<String>]) -> Option<String> {
    let parts: Vec<&String> = parts.iter().flatten().collect();
    (!parts.is_empty()).then(|| parts.iter().map(|part| part.as_str()).collect::<Vec<_>>().join(" · "))
}

/// Une tuile qui mène à sa page (`StatTile to=…`).
fn linked(tile: Div, id: &'static str, path: &'static str) -> impl IntoElement {
    div()
        .id(id)
        .flex_1()
        .min_w_0()
        .cursor_pointer()
        .child(tile)
        .on_click(move |_, _, cx: &mut App| route::navigate(path, cx))
}

/// Une ligne de la carte de santé (`HealthRow`) : l'icône, le nom, l'état, le détail.
/// `versioned` : Jellyfin dit « Version 10.11.11 » ; la base, son moteur tel quel (« SQLite 3.46.0 »).
fn health_row(glyph: Icon, name: String, health: Option<&AdminServiceHealth>, versioned: bool) -> Div {
    let p = theme::palette();
    let state = health.map(|health| health.state);
    let (tone, key) = match state {
        Some("connected") => (Tone::Success, "admin:homeStateConnected"),
        Some("error") => (Tone::Error, "admin:homeStateError"),
        Some("not_configured") => (Tone::Neutral, "admin:homeStateNotConfigured"),
        _ => (Tone::Neutral, "admin:homeStateUnknown"),
    };
    let detail = health.and_then(|health| health.version.clone()).map(|version| {
        if versioned {
            t!("admin:homeVersion", version = version)
        } else {
            version
        }
    });
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .items_start()
        .gap(px(12.0))
        .rounded(theme::RADIUS_XL)
        .bg(p.surface_2)
        .p(px(12.0))
        .child(
            div()
                .size(px(36.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_MD)
                .bg(p.fill_soft)
                .child(icon(glyph, px(18.0), p.text_secondary)),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .truncate()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.text_primary)
                        .child(name),
                )
                .child(
                    div()
                        .mt(px(6.0))
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_x(px(8.0))
                        .gap_y(px(4.0))
                        .child(kit::pill(tone, t!(key), true))
                        .children(
                            detail.map(|detail| div().text_size(px(12.0)).text_color(p.text_tertiary).child(detail)),
                        ),
                ),
        )
}

/// « État du serveur » : Jellyfin et la base, et « Jellyfin › » vers la page des services.
pub(super) fn health_card(activity: Option<&AdminActivity>) -> Div {
    let p = theme::palette();
    let health = activity.and_then(|activity| activity.health.as_ref());
    // `btn btn-ghost btn-sm` : « Jellyfin » et son chevron.
    let manage = div()
        .id("health-manage")
        .h(px(32.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .gap(px(4.0))
        .rounded(theme::RADIUS_PILL)
        .text_size(px(13.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.text_secondary)
        .cursor_pointer()
        .hover(|style| style.bg(theme::palette().fill_subtle))
        .child(t!("admin:homeHealthManage"))
        .child(icon(Icon::CaretRight, px(14.0), p.text_tertiary))
        .on_click(|_, _, cx: &mut App| route::navigate("/admin/services", cx));
    let body = match (activity, health) {
        (Some(_), None) => div()
            .text_size(px(14.0))
            .text_color(p.text_tertiary)
            .child(t!("admin:homeHealthUnavailable")),
        _ => div()
            .flex()
            .gap(px(12.0))
            .child(health_row(
                Icon::FilmSlate,
                t!("admin:homeJellyfin"),
                health.map(|health| &health.jellyfin),
                true,
            ))
            .child(health_row(
                Icon::Database,
                t!("admin:homeDatabase"),
                health.map(|health| &health.database),
                false,
            )),
    };
    tentacle_gpui_kit::components::panel()
        .flex_1()
        .min_w_0()
        .p(px(20.0))
        .child(
            div()
                .mb(px(16.0))
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_scale(theme::HEADING_3)
                        .text_color(p.text_primary)
                        .child(t!("admin:homeHealthTitle")),
                )
                .child(manage),
        )
        .child(body)
}

/// Les six tuiles, trois par ligne.
pub(super) fn tiles(activity: Option<&AdminActivity>) -> Div {
    let loading = activity.is_none();
    let unavailable = || Some(t!("admin:homeUnavailable"));
    let sessions = activity.and_then(|a| a.sessions.as_ref());
    let sessions_tile = stat_tile(
        "tile-sessions",
        t!("admin:homeSessionsLabel"),
        sessions.map(|s| s.playing.to_string()),
        match sessions {
            None => unavailable(),
            Some(s) if s.playing == 0 && s.groups == 0 => Some(t!("admin:homeSessionsNone")),
            Some(s) => joined(&[
                (s.paused > 0).then(|| t!("admin:homeSessionsPaused", count = s.paused)),
                (s.groups > 0).then(|| t!("admin:homeSessionsGroups", count = s.groups)),
            ]),
        },
        Icon::MonitorPlay,
        if sessions.is_some_and(|s| s.playing > 0) {
            TileTone::Brand
        } else {
            TileTone::Default
        },
        loading,
    );
    let open = activity.and_then(|a| a.tickets_open);
    let in_progress = activity.and_then(|a| a.tickets_in_progress).unwrap_or(0.0);
    let tickets_tile = stat_tile(
        "tile-tickets",
        t!("admin:homeTicketsLabel"),
        open.map(|open| format!("{open}")),
        match open {
            None => unavailable(),
            Some(_) if in_progress > 0.0 => Some(t!("admin:homeTicketsInProgress", count = in_progress)),
            Some(0.0) => Some(t!("admin:homeTicketsNone")),
            Some(_) => None,
        },
        Icon::Lifebuoy,
        if open.is_some_and(|open| open > 0.0) {
            TileTone::Warning
        } else {
            TileTone::Default
        },
        loading,
    );
    let plugins = activity.and_then(|a| a.plugins.as_ref());
    let plugins_tile = stat_tile(
        "tile-plugins",
        t!("admin:homePluginsLabel"),
        plugins.and_then(|p| p.updates).map(|updates| updates.to_string()),
        match plugins {
            None => unavailable(),
            Some(p) => joined(&[
                (p.restart_required > 0).then(|| t!("admin:homePluginsRestart")),
                Some(if p.updates.is_none() {
                    t!("admin:homePluginsCatalogError")
                } else {
                    t!("admin:homePluginsInstalled", count = p.installed)
                }),
            ]),
        },
        Icon::PuzzlePiece,
        if plugins.is_some_and(|p| p.updates.unwrap_or(0) > 0 || p.restart_required > 0) {
            TileTone::Warning
        } else {
            TileTone::Default
        },
        loading,
    );
    let accounts = activity.and_then(|a| a.accounts.as_ref());
    let accounts_tile = stat_tile(
        "tile-accounts",
        t!("admin:homeAccountsLabel"),
        accounts.map(|a| a.total.to_string()),
        match accounts {
            None => unavailable(),
            Some(a) => joined(&[
                Some(t!("admin:homeAccountsAdmins", count = a.admins)),
                (a.disabled > 0).then(|| t!("admin:homeAccountsDisabled", count = a.disabled)),
            ]),
        },
        Icon::Users,
        TileTone::Default,
        loading,
    );
    let invites = activity.and_then(|a| a.invites.as_ref());
    let invites_tile = stat_tile(
        "tile-invites",
        t!("admin:homeInvitesLabel"),
        invites.map(|i| i.active.to_string()),
        match invites {
            None => unavailable(),
            Some(i) if i.active > 0 => Some(t!("admin:homeInvitesSeats", count = i.seats_left)),
            Some(_) => Some(t!("admin:homeInvitesNone")),
        },
        Icon::EnvelopeSimple,
        TileTone::Default,
        loading,
    );
    let downloads = activity.and_then(|a| a.downloads.as_ref());
    let downloads_tile = stat_tile(
        "tile-downloads",
        t!("admin:homeDownloadsLabel"),
        downloads.map(|d| d.allowed.to_string()),
        match downloads {
            None => unavailable(),
            Some(d) => Some(t!("admin:homeDownloadsOf", count = d.total)),
        },
        Icon::DownloadSimple,
        TileTone::Default,
        loading,
    );
    let row = || div().flex().gap(px(16.0));
    div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            row()
                .child(linked(sessions_tile, "go-sessions", "/admin/sessions"))
                .child(linked(tickets_tile, "go-tickets", "/admin/tickets"))
                .child(linked(plugins_tile, "go-plugins", "/admin/plugins")),
        )
        .child(
            row()
                .child(linked(accounts_tile, "go-accounts", "/admin/users"))
                .child(linked(invites_tile, "go-invites", "/admin/invites"))
                .child(linked(downloads_tile, "go-downloads", "/admin/downloads")),
        )
}

/// « Raccourcis » : créer une invitation, jumeler un téléviseur, voir l'app comme un utilisateur.
pub(super) fn shortcuts(cx: &App) -> Div {
    let shortcut = |id: &'static str, glyph: Icon, label: String, path: &'static str| {
        Button::new(id, label)
            .variant(ButtonVariant::Soft)
            .icon(glyph)
            .on_click(move |_, _, cx| route::navigate(path, cx))
    };
    kit::section(Some(t!("admin:homeShortcutsTitle")), None, false).child(
        div()
            .px(px(20.0))
            .pb(px(20.0))
            .pt(px(16.0))
            .flex()
            .flex_wrap()
            .gap(px(8.0))
            .child(shortcut(
                "shortcut-invite",
                Icon::UserPlus,
                t!("admin:homeShortcutInvite"),
                "/admin/invites",
            ))
            // `/pair-device` (zone `comptes`) : proposé seulement s'il existe, comme dans la barre.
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
