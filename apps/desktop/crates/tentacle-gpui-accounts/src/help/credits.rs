//! Le GÉNÉRIQUE : ce que ce bureau embarque et avec quoi il parle, composé comme au bas d'une affiche —
//! chaque nom est un lien. Dessous, qui fait quoi, la licence, les composants tiers, l'avertissement.
//!
//! Une page de licences ne nomme que ce qui est LIVRÉ : les noms de la maquette qui ne le sont pas ici
//! (Fastify, Prisma… sont au serveur) n'y sont pas.
use gpui::{
    AnyElement, Context, IntoElement, ParentElement, Render, ScrollHandle, SharedString, Styled, Window, div,
    prelude::*, px,
};
use tentacle_gpui_kit::components::{TitleSize, Titled as _, title};
use tentacle_gpui_kit::{Icon, bench, comeback, i18n, icon, page, t, theme};

use super::{heading, prose, room};

/// Un nom du générique : son adresse, et la phrase qui dit ce qu'il fait ici (aucune : il ne se détaille pas).
type Name = (&'static str, &'static str, Option<&'static str>);

/// Les métiers, dans l'ordre où ils défilent : la clé de leur nom, et qui les tient.
const BILLING: [(&str, &[Name]); 7] = [
    ("interface", &[("GPUI", "https://www.gpui.rs", Some("about:techGpui"))]),
    (
        "player",
        &[
            ("mpv", "https://mpv.io", Some("about:techMpv")),
            ("FFmpeg", "https://ffmpeg.org", Some("about:techFFmpeg")),
            (
                "MoltenVK",
                "https://github.com/KhronosGroup/MoltenVK",
                Some("about:techMoltenVK"),
            ),
        ],
    ),
    (
        "language",
        &[("Rust", "https://www.rust-lang.org", Some("about:techRust"))],
    ),
    (
        "media",
        &[("Jellyfin", "https://jellyfin.org", Some("about:serviceJellyfin"))],
    ),
    ("icons", &[("Phosphor", "https://phosphoricons.com", None)]),
    (
        "letters",
        &[
            ("Bricolage Grotesque", "https://github.com/ateliertriay/bricolage", None),
            ("Figtree", "https://github.com/erikdkennedy/figtree", None),
        ],
    ),
    (
        "thanks",
        &[(
            "VoidTV",
            "https://github.com/hritwikjohri/VoidTV-for-jellyfin",
            Some("about:techVoidTV"),
        )],
    ),
];

pub struct CreditsPage {
    scroll: ScrollHandle,
}

impl CreditsPage {
    pub fn new(cx: &mut Context<Self>) -> Self {
        Self {
            scroll: page::scroll(cx),
        }
    }
}

/// Le corps du générique, qui suit la largeur de la fenêtre. PUR.
fn billing_size(width: f32) -> f32 {
    (width * 0.031).clamp(26.0, 46.0).round()
}

/// Un nom : l'étroite des affiches, la couleur vive au survol, son site au clic.
fn name(entry: &'static Name, size: f32) -> AnyElement {
    let p = theme::palette();
    let (label, url, key) = *entry;
    div()
        .id(SharedString::from(format!("credits-{label}")))
        .relative()
        .children(bench::probe(format!("credits.{label}")))
        .title(key.map(i18n::tr).unwrap_or_default())
        .cursor_pointer()
        .whitespace_nowrap()
        .font_weight(theme::WEIGHT_BOLD)
        .text_size(px(size))
        .text_color(p.text_primary)
        .hover(move |style| style.text_color(p.accent))
        .child(label)
        .on_click(move |_, _, cx| cx.open_url(url))
        .into_any_element()
}

fn billing(width: gpui::Pixels, window: &Window) -> gpui::Div {
    let p = theme::palette();
    let size = billing_size(f32::from(window.viewport_size().width));
    let trade = |(key, names): &'static (&'static str, &'static [Name])| {
        // Un métier et ses noms se suivent sans se quitter d'une ligne à l'autre.
        div()
            .flex()
            .flex_wrap()
            .justify_center()
            .items_center()
            .gap_x(px(size * 0.42))
            .child(
                div()
                    .whitespace_nowrap()
                    .text_size(px((size * 0.62).round()))
                    .font_weight(theme::WEIGHT_LIGHT)
                    .text_color(p.text_tertiary)
                    .child(i18n::tr(&format!("mueSettings:credits.{key}"))),
            )
            .children(names.iter().map(|entry| name(entry, size)))
    };
    div()
        .mt(px(44.0))
        .mx_auto()
        .w(width)
        .max_w_full()
        .flex()
        .flex_wrap()
        .justify_center()
        .gap_x(px(size * 0.7))
        .font_family(theme::FONT_TITLE)
        .line_height(px((size * 1.12).round()))
        .children(BILLING.iter().map(trade))
}

/// Qui fait quoi : le nom, sa phrase, la flèche « ouvrir ».
fn duty(index: usize, (label, url, key): (&'static str, &'static str, &'static str)) -> impl IntoElement {
    let p = theme::palette();
    let group = SharedString::from(format!("credits-row-{label}"));
    div()
        .id(group.clone())
        .group(group.clone())
        .flex()
        .items_center()
        .justify_between()
        .gap(px(16.0))
        .py(px(12.0))
        .when(index > 0, |row| row.border_t_1().border_color(p.border_subtle))
        .cursor_pointer()
        .child(
            div()
                .min_w_0()
                .child(
                    div()
                        .text_size(px(15.0))
                        .line_height(px(22.0))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .group_hover(group, move |style| style.text_color(p.accent))
                        .child(label),
                )
                .child(
                    div()
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .text_color(p.text_tertiary)
                        .child(i18n::tr(key)),
                ),
        )
        .child(icon(Icon::ArrowSquareOut, px(17.0), p.text_tertiary))
        .on_click(move |_, _, cx| cx.open_url(url))
}

impl Render for CreditsPage {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        comeback::name(t!("mueSettings:credits.title"), cx);
        // Les couleurs de l'utilisateur à pleine voix, comme la maquette.
        theme::film::own_theme(cx);
        let p = theme::palette();
        let (wide, column) = (room(1000.0, window), room(900.0, window));
        let duties = BILLING
            .iter()
            .flat_map(|(_, names)| names.iter())
            .filter_map(|(label, url, key)| Some((*label, *url, (*key)?)));
        let details = div()
            .mt(px(70.0))
            .mx_auto()
            .w(column)
            .max_w_full()
            .child(
                tentacle_gpui_kit::components::panel()
                    .px(px(22.0))
                    .py(px(20.0))
                    .child(crate::settings::panel_title(t!("mueSettings:credits.details"), None))
                    .children(duties.enumerate().map(|(index, entry)| duty(index, entry))),
            )
            .child(heading(t!("about:license"), column))
            .child(prose(t!("about:licenseText")))
            .child(prose(t!("about:licenseTextDesktop")).mt(px(12.0)))
            .child(super::licenses::section(column))
            .child(
                div()
                    .mt(px(48.0))
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .text_color(p.text_tertiary)
                    .child(t!("about:creditsDisclaimer")),
            );
        div()
            .id("credits-page")
            .size_full()
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .child(
                div()
                    .pt(page::TOP)
                    .pb(px(110.0))
                    .pl(page::PAD_LEFT)
                    .pr(page::PAD_RIGHT)
                    .child(
                        div().flex().justify_center().text_center().child(
                            title(t!("mueSettings:credits.title"), TitleSize::D1)
                                .max_width(wide)
                                .color(p.text_primary),
                        ),
                    )
                    .child(
                        div()
                            .mt(px(12.0))
                            .flex()
                            .justify_center()
                            .child(prose(t!("about:creditsIntro")).max_w(px(560.0)).text_center()),
                    )
                    .child(billing(wide, window))
                    .child(details),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::billing_size;

    #[test]
    fn the_billing_follows_the_page_between_two_sizes() {
        assert_eq!(billing_size(400.0), 26.0);
        assert_eq!(billing_size(1440.0), 45.0);
        assert_eq!(billing_size(2400.0), 46.0);
    }
}
