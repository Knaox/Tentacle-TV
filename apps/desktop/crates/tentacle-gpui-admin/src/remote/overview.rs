//! « En un coup d'œil » (`RemoteOverview`) : ce que reçoivent les applications à la maison et hors
//! de la maison, pour Tentacle et pour les vidéos ; puis le HTTPS et les CorsHosts de Jellyfin.
//! Rien ne s'y règle. (L'adresse publique de la box, lue par un service d'écho : pas encore.)
use gpui::{Div, FontWeight, ParentElement, Styled, div, prelude::FluentBuilder, px};
use serde_json::Value;
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::{RemoteData, text};
use crate::kit::{self, Tone};
use crate::pan;

/// Une origine telle qu'on la lit : `tentacle://app` est « l'application de bureau ».
fn readable(origins: &Value) -> Vec<String> {
    origins
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(Value::as_str)
                .map(|origin| {
                    if origin.starts_with("tentacle://") {
                        t!("remoteAccess:corsDesktop")
                    } else {
                        origin.to_owned()
                    }
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Une étape du chemin : son signe, son nom, ce qu'elle dit d'elle.
fn step(glyph: Icon, name: String, phrase: String) -> Div {
    let p = theme::palette();
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .items_center()
        .text_center()
        .child(icon(glyph, px(42.0), p.accent))
        .child(pan::heading(name).mt(px(10.0)).max_w_full().truncate())
        .child(pan::hint(phrase).max_w_full().truncate())
}

/// Le chemin, d'un appareil à Tentacle : ce qui le mène (un mandataire, un port ouvert, ou rien).
fn path(state: &Value) -> Div {
    let p = theme::palette();
    let public_url = text(state, "/publicUrl");
    let proxy = match text(state, "/settings/proxy") {
        "" => "none",
        known => known,
    };
    let title = match proxy {
        "caddy" | "traefik" | "other" => t!(&format!("remoteAccess:proxy_{proxy}_title")),
        _ => t!("remoteAccess:proxy_none_title"),
    };
    let (reach, way) = if public_url.is_empty() {
        ("mueAdmin:remote.atHome", "mueAdmin:remote.noPublic")
    } else if public_url.starts_with("https://") {
        ("mueAdmin:remote.anywhere", "remoteAccess:overviewHttps")
    } else {
        ("mueAdmin:remote.anywhere", "remoteAccess:overviewHttp")
    };
    let local = [text(state, "/settings/localUrl"), text(state, "/derivedLocalUrl")]
        .into_iter()
        .find(|url| !url.is_empty())
        .map(|url| url.split_once("://").map_or(url, |(_, rest)| rest).to_owned())
        .unwrap_or_else(|| t!("mueAdmin:remote.server"));
    let link = || div().w(px(60.0)).h(px(4.0)).flex_none().rounded(px(2.0)).bg(p.accent);
    pan::pan()
        .py(px(34.0))
        .flex()
        .items_center()
        .gap(px(16.0))
        .child(step(Icon::Devices, t!("mueAdmin:remote.devices"), t!(reach)))
        .child(link())
        .child(step(
            if public_url.starts_with("https://") {
                Icon::ShieldCheck
            } else {
                Icon::Globe
            },
            title,
            t!(way),
        ))
        .child(link())
        .child(step(Icon::HardDrives, "Tentacle".to_owned(), local))
}

/// Une ligne (`Row`) : le libellé, l'adresse en chasse fixe — sinon ce qui la remplace —, le détail.
fn row(label: String, value: Option<String>, detail: Option<String>, fallback: String) -> Div {
    let p = theme::palette();
    div()
        .min_w_0()
        .child(
            div()
                .text_size(px(13.0))
                .line_height(px(19.0))
                .text_color(p.text_tertiary)
                .child(label),
        )
        .child(
            div()
                .mt(px(2.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .child(match value {
                    Some(value) => div()
                        .font_family(tentacle_gpui_kit::theme::FONT_MONO)
                        .text_color(p.text_primary)
                        .child(value),
                    None => div().text_color(p.text_secondary).child(fallback),
                })
                .children(detail.map(|detail| {
                    div()
                        .mt(px(2.0))
                        .text_size(px(13.0))
                        .line_height(px(19.0))
                        .text_color(p.text_tertiary)
                        .child(detail)
                })),
        )
}

/// Un lieu (`Place`) : `rounded-tile bg-surface-2 p-4`, l'icône et le titre, puis ses lignes.
fn place(glyph: Icon, title: String, rows: Div) -> Div {
    let p = theme::palette();
    div()
        .flex_1()
        .min_w_0()
        .rounded(px(14.0))
        .bg(p.fill_subtle)
        .p(px(16.0))
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .text_size(px(14.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary)
                .child(icon(glyph, px(16.0), p.text_tertiary))
                .child(title),
        )
        .child(rows.mt(px(12.0)).flex().flex_col().gap(px(12.0)))
}

pub(super) fn render(data: &RemoteData) -> Div {
    let p = theme::palette();
    let state = &data.state;
    let enabled = state.pointer("/directPlay/enabled") == Some(&Value::Bool(true));
    let private = text(state, "/directPlay/privateUrl");
    let direct_on = enabled && !private.is_empty();
    let local = text(state, "/settings/localUrl");
    let derived = text(state, "/derivedLocalUrl");
    let home = [local, derived]
        .into_iter()
        .find(|url| !url.is_empty())
        .map(str::to_owned);
    let public_url = text(state, "/publicUrl");
    let jellyfin_public = text(state, "/directPlay/publicUrl");
    let direct_off = state.pointer("/directPlay/enabled") == Some(&Value::Bool(false));
    let home_rows = div()
        .child(row(
            t!("remoteAccess:overviewTentacle"),
            home,
            None,
            t!("remoteAccess:overviewHomeTentacle"),
        ))
        .child(row(
            t!("remoteAccess:overviewJellyfin"),
            direct_on.then(|| private.to_owned()),
            direct_on.then(|| t!("remoteAccess:overviewDirect")),
            t!(if direct_off {
                "remoteAccess:overviewDirectOff"
            } else {
                "remoteAccess:overviewViaTentacle"
            }),
        ));
    let away_rows = if public_url.is_empty() {
        div().child(
            div()
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(p.text_secondary)
                .child(t!("remoteAccess:overviewNoPublic")),
        )
    } else {
        let direct_public = direct_on && !jellyfin_public.is_empty();
        div()
            .child(row(
                t!("remoteAccess:overviewTentacle"),
                Some(public_url.to_owned()),
                None,
                String::new(),
            ))
            .child(row(
                t!("remoteAccess:overviewJellyfin"),
                direct_public.then(|| jellyfin_public.to_owned()),
                direct_public.then(|| t!("remoteAccess:overviewDirect")),
                t!("remoteAccess:overviewViaTentacle"),
            ))
    };
    let cors_status = text(state, "/jellyfinCors/status");
    let mut pills = div().flex().flex_wrap().gap(px(8.0));
    if !public_url.is_empty() {
        let https = public_url.starts_with("https://");
        pills = pills.child(kit::pill(
            if https { Tone::Success } else { Tone::Warning },
            t!(if https {
                "remoteAccess:overviewHttps"
            } else {
                "remoteAccess:overviewHttp"
            }),
            true,
        ));
    }
    if !cors_status.is_empty() {
        let tone = match cors_status {
            "open" | "ready" | "updated" => Tone::Success,
            "unreachable" => Tone::Warning,
            _ => Tone::Neutral,
        };
        pills = pills.child(kit::pill(tone, t!(&format!("remoteAccess:cors_{cors_status}")), true));
    }
    let origins = readable(state.pointer("/jellyfinCors/origins").unwrap_or(&Value::Null));
    let cors_line = if cors_status == "open" {
        Some(t!("remoteAccess:corsOpenBody"))
    } else if !origins.is_empty() && !cors_status.is_empty() {
        Some(t!("remoteAccess:corsOrigins", list = origins.join(", ")))
    } else {
        None
    };
    let body = div()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            div()
                .flex()
                .gap(px(12.0))
                .child(place(Icon::House, t!("remoteAccess:overviewHome"), home_rows))
                .child(place(Icon::Globe, t!("remoteAccess:overviewAway"), away_rows)),
        )
        .child(pills)
        .when_some(cors_line, |body, line| {
            body.child(
                div()
                    .text_size(px(13.0))
                    .line_height(px(19.0))
                    .text_color(p.text_tertiary)
                    .child(line),
            )
        });
    kit::body().child(path(state)).child(
        pan::titled(t!("remoteAccess:overviewTitle"))
            .child(pan::hint(t!("remoteAccess:overviewDescription")).max_w(px(640.0)))
            .child(body.mt(px(14.0))),
    )
}
