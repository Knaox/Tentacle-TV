//! Ce qui se replie sous une entrée (`EntryDetails.tsx`) — une phrase, ou les adresses que le
//! serveur a sondées (`LinkEndpointLine.tsx`) — et l'icône de chaque entrée (`ICON`).
use gpui::{Div, FontWeight, ParentElement, Styled, div, prelude::FluentBuilder, px};
use tentacle_client::{LinkCheckVerdict, LinkEndpointVerdict};
use tentacle_gpui_kit::i18n::{current_lang, lookup, translate_with};
use tentacle_gpui_kit::{Icon, icon, t, theme};

/// L'icône d'une entrée (Phosphor, comme la référence).
pub fn entry_icon(id: &str, variant: Option<&str>) -> Icon {
    if id == "publicUrl" && variant == Some("not-https") {
        return Icon::LockOpen;
    }
    match id {
        "jellyfinNotConfigured" => Icon::Plugs,
        "jellyfinUnreachable" => Icon::LinkBreak,
        "jellyfinKeyRejected" => Icon::Key,
        "databaseDown" | "databaseSourceChanged" | "databaseNeverMigrated" => Icon::Database,
        "jellyfinIncompatible" => Icon::WarningOctagon,
        "serverUpdateRequired" => Icon::ArrowCircleUp,
        "extensionsRefused" => Icon::PuzzlePiece,
        "publicUrl" => Icon::Globe,
        "tmdbKey" => Icon::Sparkle,
        "jellyfin" => Icon::SlidersHorizontal,
        "segmentPlugins" => Icon::SkipForward,
        "directPlay" => Icon::Lightning,
        _ => Icon::DownloadSimple,
    }
}

/// Le détail d'une entrée dont c'est la liste des adresses (lien public, lecture directe).
pub fn has_link_details(id: &str) -> bool {
    matches!(id, "publicUrl" | "directPlay")
}

/// Le détail en une phrase (`rounded-field bg-surface-2 px-3 py-2 text-xs leading-relaxed`).
pub fn text_details(text: String) -> Div {
    let p = theme::palette();
    div()
        .max_w(px(768.0))
        .rounded(theme::RADIUS_MD)
        .bg(p.surface_2)
        .px(px(12.0))
        .py(px(8.0))
        .text_size(px(12.0))
        .line_height(px(19.5))
        .text_color(p.text_secondary)
        .child(text)
}

/// Les adresses sondées d'une entrée ; rien si le serveur ne les a pas dites.
pub fn link_details(check: Option<&LinkCheckVerdict>, variant: Option<&str>) -> Div {
    let Some(check) = check else { return div() };
    let p = theme::palette();
    let filled = check.endpoints.iter().any(|endpoint| endpoint.url.is_some());
    let mut grid = div().flex().flex_wrap().gap(px(8.0));
    for endpoint in check
        .endpoints
        .iter()
        .filter(|endpoint| filled || endpoint.role == "tentacle")
    {
        grid = grid.child(endpoint_line(endpoint, variant).w(px(380.0)));
    }
    let mut block = div().max_w(px(768.0)).flex().flex_col().gap(px(8.0)).child(grid);
    for note in &check.notes {
        block = block.child(
            div()
                .text_size(px(12.0))
                .line_height(px(19.5))
                .text_color(p.text_tertiary)
                .child(t!(&format!("serverLinks:note_{note}"))),
        );
    }
    block
}

/// Une adresse et ce que sa sonde a trouvé — icône ET texte.
fn endpoint_line(endpoint: &LinkEndpointVerdict, hide: Option<&str>) -> Div {
    let p = theme::palette();
    let hidden: Vec<&str> = hide.into_iter().collect();
    let shown = endpoint.shown_without(&hidden);
    let (glyph, color) = match shown.tone {
        "success" => (Icon::CheckCircleBold, p.status_success_fg),
        "warning" => (Icon::WarningCircleBold, p.status_warning_fg),
        _ => (Icon::CircleDashedBold, p.text_tertiary),
    };
    let lines: Vec<String> = if shown.issues.is_empty() {
        vec![status_text(endpoint)]
    } else {
        shown.issues.iter().map(|issue| issue_text(issue, endpoint)).collect()
    };
    let head = div()
        .flex()
        .flex_wrap()
        .items_baseline()
        .gap_x(px(8.0))
        .text_size(px(12.0))
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.text_secondary)
                .child(t!(&format!("serverLinks:role_{}", endpoint.role))),
        )
        .when_some(endpoint.url.clone(), |head, url| {
            head.child(div().text_size(px(11.0)).text_color(p.text_tertiary).child(url))
        });
    let mut list = div().mt(px(4.0)).flex().flex_col().gap(px(4.0));
    for line in lines {
        list = list.child(
            div()
                .flex()
                .items_start()
                .gap(px(6.0))
                .text_size(px(12.0))
                .line_height(px(19.5))
                .text_color(color)
                .child(icon(glyph, px(14.0), color).mt(px(2.0)))
                .child(line),
        );
    }
    div()
        .min_w_0()
        .rounded(theme::RADIUS_MD)
        .bg(p.surface_2)
        .px(px(12.0))
        .py(px(8.0))
        .child(head)
        .child(list)
}

/// Le mot d'un souci — sa variante propre au rôle d'abord.
fn issue_text(issue: &str, endpoint: &LinkEndpointVerdict) -> String {
    let lang = current_lang();
    let status = endpoint
        .probe
        .as_ref()
        .and_then(|probe| probe.http_status)
        .map(|status| status.to_string())
        .unwrap_or_default();
    let precise = format!("serverLinks:issue_{issue}_{}", endpoint.role);
    let key = if lookup(lang, &precise).is_some() {
        precise
    } else {
        format!("serverLinks:issue_{issue}")
    };
    translate_with(lang, &key, &[("status", status)])
}

/// Ce que dit l'adresse quand elle n'a aucun souci.
fn status_text(endpoint: &LinkEndpointVerdict) -> String {
    match (&endpoint.url, &endpoint.probe) {
        (None, _) => t!("serverLinks:endpointMissing"),
        (_, Some(probe)) if probe.result == "ok" => {
            if endpoint.role == "tentacle" {
                t!("serverLinks:probe_ok_tentacle")
            } else {
                t!(
                    "serverLinks:probe_ok_jellyfin",
                    version = probe.version.clone().unwrap_or_else(|| "?".into())
                )
            }
        }
        _ => t!("serverLinks:state_unknown"),
    }
}
