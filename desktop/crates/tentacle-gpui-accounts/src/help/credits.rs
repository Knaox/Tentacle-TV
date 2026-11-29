//! « Crédits & Licences » (`Credits.tsx`) : l'en-tête (30 / 650, l'intro), les technologies et
//! les services compatibles (lignes de 2,5 de marge, filets, nom en accent 14 / 600, phrase en
//! 12 tertiaire, la flèche « ouvrir » de 16), la licence, l'avertissement. Colonne de 672.
//!
//! Les technologies sont celles QUE CE BUREAU EMBARQUE (GPUI et Rust à la place de React et de
//! CEF) : une page de licences ne nomme que ce qui est livré. Les lignes communes gardent les mots
//! de la référence.
use gpui::{Context, ElementId, IntoElement, ParentElement, Render, SharedString, Styled, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::back_button;
use tentacle_gpui_kit::theme::{self, TextScale};
use tentacle_gpui_kit::{Icon, i18n, icon, route, t};

use super::{column, frame, heading};
use crate::text::tracked_title;

/// `text-[1.875rem] font-[650] leading-[1.15] tracking-[-0.02em]`.
const TITLE: TextScale = TextScale {
    size: px(30.0),
    line_height: px(34.5),
    weight: Some(theme::WEIGHT_650),
    display: true,
    tracking_em: -0.02,
};

/// Ce que le bureau GPUI embarque : (nom, adresse, clé de sa phrase).
const TECH_STACK: [(&str, &str, &str); 6] = [
    ("GPUI", "https://www.gpui.rs", "about:techGpui"),
    ("Rust", "https://www.rust-lang.org", "about:techRust"),
    ("mpv", "https://mpv.io", "about:techMpv"),
    ("FFmpeg", "https://ffmpeg.org", "about:techFFmpeg"),
    (
        "MoltenVK",
        "https://github.com/KhronosGroup/MoltenVK",
        "about:techMoltenVK",
    ),
    (
        "VoidTV",
        "https://github.com/hritwikjohri/VoidTV-for-jellyfin",
        "about:techVoidTV",
    ),
];
const SERVICES: [(&str, &str, &str); 1] = [("Jellyfin", "https://jellyfin.org", "about:serviceJellyfin")];

pub struct CreditsPage;

/// Une ligne : le nom (lien), sa phrase, la flèche « ouvrir » à droite.
fn link_row(index: usize, (name, url, key): (&'static str, &'static str, &'static str)) -> gpui::Stateful<gpui::Div> {
    let p = theme::palette();
    let group = SharedString::from(format!("credits-{name}"));
    div()
        .id(ElementId::Name(group.clone()))
        .group(group.clone())
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .py(px(10.0))
        .when(index > 0, |row| row.border_t_1().border_color(p.border_subtle))
        .cursor_pointer()
        .child(
            div()
                .child(
                    div()
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .text_color(p.accent)
                        .group_hover(group, |style| style.underline())
                        .child(name),
                )
                .child(
                    div()
                        .text_size(px(12.0))
                        .line_height(px(16.0))
                        .text_color(p.text_tertiary)
                        .child(i18n::tr(key)),
                ),
        )
        .child(icon(Icon::ArrowSquareOut, px(16.0), p.text_quaternary))
        .on_click(move |_, _, cx| cx.open_url(url))
}

fn paragraph(text: String) -> gpui::Div {
    div()
        .mt(px(12.0))
        .text_size(px(14.0))
        .line_height(px(22.75))
        .text_color(theme::palette().text_tertiary)
        .child(text)
}

impl Render for CreditsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let back = back_button("credits.back", false).on_click(|_, _, cx| {
            if !route::back(cx) {
                route::replace("/", cx);
            }
        });
        let header = div()
            .flex()
            .items_start()
            .gap(px(12.0))
            .child(div().ml(px(-4.0)).flex_none().child(back))
            .child(
                div()
                    .min_w_0()
                    .pt(px(2.0))
                    .child(tracked_title(
                        t!("about:creditsTitle"),
                        TITLE,
                        p.text_primary,
                        px(560.0),
                        window,
                    ))
                    .child(
                        div()
                            .mt(px(6.0))
                            .max_w(px(546.0))
                            .text_size(px(14.0))
                            .line_height(px(22.75))
                            .text_color(p.text_secondary)
                            .child(t!("about:creditsIntro")),
                    ),
            );
        let list = |rows: &[(&'static str, &'static str, &'static str)]| {
            div().mt(px(12.0)).children(
                rows.iter()
                    .copied()
                    .enumerate()
                    .map(|(index, row)| link_row(index, row)),
            )
        };
        let body = column(px(48.0))
            .child(header)
            .child(heading(t!("about:technologies"), window))
            .child(list(&TECH_STACK))
            .child(heading(t!("about:compatibleServices"), window))
            .child(list(&SERVICES))
            .child(heading(t!("about:license"), window))
            .child(paragraph(t!("about:licenseText")))
            .child(paragraph(t!("about:licenseTextDesktop")))
            .child(super::licenses::section(window))
            .child(
                div()
                    .mt(px(48.0))
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .text_color(p.text_quaternary)
                    .child(t!("about:creditsDisclaimer")),
            );
        frame("credits-page", body, cx)
    }
}
