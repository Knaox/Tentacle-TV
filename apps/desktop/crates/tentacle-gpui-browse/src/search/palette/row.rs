//! UNE OPTION de la palette — `RowShell`, `ItemRow`, `PersonRow`, `EpisodeRow`, `RecentRow`,
//! `ResumeRow`, `AllResultsRow`, `TopItemHit`, `TopPersonHit`, `FacetChip` : 52 de haut, l'active
//! sur `--fill-soft` avec son trait d'accent et « ↵ » ; le meilleur résultat en grand (affiche de
//! 64 × 96, « Lire ») ; les puces des genres et des studios.
use gpui::{AnyElement, Context, Div, SharedString, Stateful, div, prelude::*, px, size};
use tentacle_client::{OmniboxImage, OmniboxLine, OmniboxSection};
use tentacle_gpui_kit::components::kbd;
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, icon};

use super::Palette;
use super::rows::said;

/// L'image d'une ligne, à sa forme.
fn thumb(index: usize, line: &OmniboxLine, top: bool) -> Option<AnyElement> {
    let p = theme::palette();
    let (width, height, radius) = match line.image {
        OmniboxImage::Poster if top => (64.0, 96.0, 10.0),
        OmniboxImage::Poster => (36.0, 54.0, 6.0),
        OmniboxImage::Wide => (64.0, 36.0, 6.0),
        OmniboxImage::Round => {
            let side = if top { 72.0 } else { 40.0 };
            (side, side, side / 2.0)
        }
        OmniboxImage::None => return None,
    };
    let frame = div()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .rounded(px(radius))
        .bg(p.fill_subtle);
    Some(match (&line.image_url, &line.initials) {
        (None, Some(initials)) => frame
            .flex()
            .items_center()
            .justify_center()
            .text_size(px(if top { 22.0 } else { 13.0 }))
            .font_weight(WEIGHT_SEMIBOLD)
            .text_color(p.text_secondary)
            .child(initials.clone())
            .into_any_element(),
        _ => frame
            .child(
                ImageBox::new(("palette-thumb", index), line.image_url.clone())
                    .display_size(size(px(width), px(height)))
                    .rounded(px(radius)),
            )
            .into_any_element(),
    })
}

/// `WatchState` : vu (une coche à l'accent) ou la jauge de progression.
fn watch_state(line: &OmniboxLine) -> Option<AnyElement> {
    let p = theme::palette();
    if line.played {
        // `title={t("watched")}` (H-6).
        let mark = div()
            .id("palette.watched")
            .tooltip(tentacle_gpui_kit::components::tip(i18n::tr("search:watched")))
            .child(icon(Icon::CheckCircleFill, px(16.0), p.accent));
        return Some(mark.into_any_element());
    }
    let progress = line.progress?;
    Some(
        div()
            .flex_none()
            .w(px(40.0))
            .h(px(4.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.fill_medium)
            .child(
                div()
                    .h_full()
                    .w(px(40.0 * (progress.min(100.0) / 100.0) as f32))
                    .rounded(theme::RADIUS_PILL)
                    .bg(theme::gauge_gradient()),
            )
            .into_any_element(),
    )
}

impl Palette {
    /// Le socle d'une option : le survol la rend active, le clic l'ouvre.
    fn shell(&self, index: usize, cx: &mut Context<Self>) -> Stateful<Div> {
        let name = SharedString::from(format!("palette.option.{index}"));
        div()
            .id(name.clone())
            .children(bench::probe(name))
            .relative()
            .child(self.reveal.measure(index))
            .cursor_pointer()
            .on_mouse_move(cx.listener(move |palette, _: &gpui::MouseMoveEvent, _, cx| {
                if palette.active != index as i64 {
                    palette.active = index as i64;
                    cx.notify();
                }
            }))
            .on_click(cx.listener(move |palette, _: &gpui::ClickEvent, window, cx| palette.activate(index, window, cx)))
    }

    pub(super) fn row(
        &self,
        index: usize,
        section: OmniboxSection,
        line: &OmniboxLine,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = theme::palette();
        let active = self.active == index as i64;
        let shell = self.shell(index, cx);
        if matches!(section, OmniboxSection::Facets | OmniboxSection::Genres) {
            let kind = (section == OmniboxSection::Facets)
                .then(|| line.meta.first().map(said))
                .flatten();
            return shell
                .flex()
                .items_center()
                .gap(px(8.0))
                .px(px(12.0))
                .py(px(6.0))
                .rounded(theme::RADIUS_PILL)
                .text_size(px(13.0))
                .bg(if active { p.accent_soft } else { p.fill_soft })
                .text_color(if active { p.text_primary } else { p.text_secondary })
                .children(kind.map(|kind| {
                    div()
                        .text_size(px(10.0))
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.text_quaternary)
                        .child(kind.to_uppercase())
                }))
                .child(div().font_weight(WEIGHT_MEDIUM).child(line.title.clone()))
                .children(
                    line.count
                        .map(|count| div().text_color(p.text_quaternary).child((count as i64).to_string())),
                )
                .into_any_element();
        }
        let top = section == OmniboxSection::Top;
        if top {
            let play = line.play_id.clone().map(|id| {
                let label = if line.progress.is_some() && !line.played {
                    "search:resume"
                } else {
                    "search:play"
                };
                div()
                    .id("palette.play")
                    .children(bench::probe("palette.play"))
                    .flex()
                    .flex_none()
                    .items_center()
                    .gap(px(6.0))
                    .h(px(32.0))
                    .px(px(14.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(theme::cta_brand_gradient())
                    .text_size(px(13.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.cta_brand_fg)
                    .cursor_pointer()
                    .on_click(cx.listener(move |palette, _: &gpui::ClickEvent, window, cx| {
                        cx.stop_propagation();
                        palette.play(id.clone(), window, cx);
                    }))
                    .child(icon(Icon::PlayFill, px(14.0), p.cta_brand_fg))
                    .child(i18n::tr(label))
            });
            return shell
                .flex()
                .items_center()
                .gap(px(16.0))
                .p(px(12.0))
                .rounded(theme::RADIUS_XL)
                .bg(if active { p.fill_soft } else { p.fill_faint })
                .children(thumb(index, line, true))
                .child(super::text::texts(line, true, self.terms()))
                .children(play)
                .into_any_element();
        }
        let leading = match section {
            OmniboxSection::Recent => Some(square(Icon::Clock, p.fill_subtle, p.text_tertiary)),
            OmniboxSection::All => Some(square(Icon::MagnifyingGlass, p.accent_soft, p.accent)),
            _ => thumb(index, line, false),
        };
        let body = if section == OmniboxSection::All {
            let label = line.meta.first().map(said).unwrap_or_default();
            div()
                .flex_1()
                .truncate()
                .text_size(px(14.0))
                .font_weight(WEIGHT_MEDIUM)
                .text_color(p.text_primary)
                .child(label)
        } else {
            super::text::texts(line, false, self.terms())
        };
        let remove = (section == OmniboxSection::Recent).then(|| {
            let query = line.title.clone();
            div()
                .id(("palette.removeRecent", index))
                .size(px(28.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .hover(move |style| style.bg(p.fill_soft))
                .tooltip(tentacle_gpui_kit::cards::tip::text(i18n::tr("search:removeRecent")))
                .on_click(cx.listener(move |palette, _: &gpui::ClickEvent, _, cx| {
                    cx.stop_propagation();
                    palette.forget(Some(query.clone()), cx);
                }))
                .child(icon(Icon::XBold, px(14.0), p.text_tertiary))
        });
        shell
            .flex()
            .items_center()
            .gap(px(12.0))
            .min_h(px(52.0))
            .px(px(12.0))
            .py(px(6.0))
            .rounded(px(12.0))
            .when(active, |row| row.bg(p.fill_soft))
            .children(active.then(|| {
                div()
                    .absolute()
                    .left_0()
                    .top(px(8.0))
                    .bottom(px(8.0))
                    .w(px(3.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(p.accent)
            }))
            .children(leading)
            .child(body)
            .children(line.badge.as_ref().map(crate::titles::badge::media_badge))
            .children(watch_state(line))
            .children(remove)
            .children(active.then(|| kbd("↵").ml(px(4.0))))
            .into_any_element()
    }
}

/// Le carré d'une récente ou de « tous les résultats » (36, `rounded-field`).
fn square(glyph: Icon, background: gpui::Rgba, ink: gpui::Rgba) -> AnyElement {
    div()
        .flex_none()
        .size(px(36.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(10.0))
        .bg(background)
        .child(icon(glyph, px(16.0), ink))
        .into_any_element()
}
