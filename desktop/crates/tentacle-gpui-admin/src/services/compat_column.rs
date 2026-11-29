//! Les deux COLONNES de la compatibilité de Jellyfin (`JellyfinCompatColumns` de CEF) : installée
//! et dernière publiée, leurs pastilles, l'explication et les notes (sondes du serveur, défauts,
//! « Publiée le … · Notes de version »).
use gpui::{
    Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::AdminCompatVerdict;
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::compat::{say, tone};
use crate::kit;

/// Une ligne de la note (`space-y-1 text-xs leading-relaxed`).
pub(super) fn small(text: String, color: gpui::Rgba) -> Div {
    div()
        .text_size(px(12.0))
        .line_height(px(19.5))
        .text_color(color)
        .child(text)
}

/// Les sondes du serveur (`text-content-secondary`, le bouclier au ton du verdict devant).
pub(super) fn probes_line(text: String, warn: bool) -> Div {
    let p = theme::palette();
    let (glyph, ink) = if warn {
        (Icon::ShieldWarning, p.status_warning_fg)
    } else {
        (Icon::ShieldCheck, p.status_success_fg)
    };
    small(String::new(), p.text_secondary)
        .flex()
        .items_start()
        .gap(px(6.0))
        .child(div().mt(px(1.0)).flex_none().child(icon(glyph, px(14.0), ink)))
        .child(div().min_w_0().child(text))
}

/// « Publiée le … » et « Notes de version » (`text-xs text-content-tertiary`, `gap-x-3`).
pub(super) fn published_line(published: Option<String>, url: Option<String>) -> Option<Div> {
    if published.is_none() && url.is_none() {
        return None;
    }
    let p = theme::palette();
    Some(
        div()
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(12.0))
            .gap_y(px(4.0))
            .text_size(px(12.0))
            .line_height(px(16.0))
            .text_color(p.text_tertiary)
            .children(published.map(|date| div().child(t!("adminJellyfin:publishedOn", date = date))))
            .children(url.map(|url| {
                div()
                    .id("compat-release-notes")
                    .flex()
                    .items_center()
                    .gap(px(4.0))
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(p.text_secondary)
                    .cursor_pointer()
                    .hover(|style| style.underline().text_color(theme::palette().text_primary))
                    .child(t!("adminJellyfin:releaseNotes"))
                    .child(icon(Icon::ArrowSquareOut, px(12.0), p.text_secondary))
                    .on_click(move |_, _, cx| cx.open_url(&url))
            })),
    )
}

/// Une colonne (`rounded-tile bg-surface-2 px-4 py-4`) : le surtitre, puis à 6 (`mt-1.5 space-y-2`)
/// « Jellyfin x.y » et ses pastilles, l'explication (14 relaxed), les notes (12 relaxed).
pub(super) fn column(
    title: String,
    verdict: Option<&AdminCompatVerdict>,
    badge: Option<Div>,
    extra: Vec<Div>,
    fallback: Option<String>,
) -> Div {
    let p = theme::palette();
    let column = div()
        .flex_1()
        .min_w_0()
        .rounded(theme::RADIUS_XL)
        .bg(p.surface_2)
        .p(px(16.0))
        .child(kit::eyebrow(title));
    let Some(verdict) = verdict else {
        return column.children(fallback.map(|said| small(said, p.text_tertiary).mt(px(6.0))));
    };
    let mut notes: Vec<Div> = verdict
        .gaps
        .iter()
        .map(|gap| small(format!("• {}", gap.label), p.status_warning_fg))
        .collect();
    if let Some(more) = &verdict.gaps_more {
        notes.push(small(say(more), p.text_tertiary));
    }
    notes.extend(extra);
    let body = div()
        .mt(px(6.0))
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(12.0))
                .gap_y(px(6.0))
                .child(
                    div()
                        .text_size(px(18.0))
                        .line_height(px(28.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(t!("adminJellyfin:compatVersion", version = verdict.version.clone())),
                )
                .child(kit::pill(
                    tone(&verdict.tone),
                    t!(&format!("adminJellyfin:{}", verdict.label_key)),
                    true,
                ))
                .children(badge),
        )
        .child(
            div()
                .text_size(px(14.0))
                .line_height(px(22.75))
                .text_color(p.text_secondary)
                .child(say(&verdict.explain)),
        )
        .when(!notes.is_empty(), |body| {
            body.child(div().flex().flex_col().gap(px(4.0)).children(notes))
        });
    column.child(body)
}
