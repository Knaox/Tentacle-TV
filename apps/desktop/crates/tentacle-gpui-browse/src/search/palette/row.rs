//! UNE LIGNE de la palette : le PREMIER résultat en grand (affiche de 72, titre étroit, « Lire » ou
//! « Reprendre » au dégradé de son film), les autres en lignes de 75 (affiche de 38, titre, faits). La ligne
//! visée, au clavier ou à la souris, est la seule éclairée.
use gpui::{AnyElement, Context, Div, SharedString, Stateful, div, prelude::*, px, size};
use tentacle_client::{OmniboxImage, OmniboxLine, OmniboxSection, OmniboxTarget};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, WEIGHT_650, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, icon};

use super::rows::said;
use super::{Palette, order};

/// L'image d'une ligne, à sa forme.
fn thumb(index: usize, line: &OmniboxLine, hero: bool) -> Option<AnyElement> {
    let p = theme::palette();
    let (width, height, radius) = match (line.image, hero) {
        (OmniboxImage::Poster, true) => (72.0, 108.0, 9.0),
        (OmniboxImage::Poster, false) => (38.0, 57.0, 5.0),
        (OmniboxImage::Wide, true) => (176.0, 99.0, 9.0),
        (OmniboxImage::Wide, false) => (92.0, 52.0, 6.0),
        (OmniboxImage::Round, true) => (88.0, 88.0, 44.0),
        (OmniboxImage::Round, false) => (46.0, 46.0, 23.0),
        (OmniboxImage::None, _) => return None,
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
            .text_size(px(if hero { 26.0 } else { 14.0 }))
            .font_weight(WEIGHT_SEMIBOLD)
            .text_color(p.text_secondary)
            .child(initials.clone())
            .into_any_element(),
        _ => frame
            .child(
                // L'adresse dans la clé : une ligne qui change de titre ne garde pas l'image d'avant.
                ImageBox::new(
                    SharedString::from(format!(
                        "palette-thumb-{index}-{}",
                        line.image_url.as_deref().unwrap_or("")
                    )),
                    line.image_url.clone(),
                )
                .display_size(size(px(width), px(height)))
                .rounded(px(radius)),
            )
            .into_any_element(),
    })
}

/// Vu (une coche) ou l'avancée, à la couleur vive.
fn watch_state(line: &OmniboxLine) -> Option<AnyElement> {
    let p = theme::palette();
    if line.played {
        let mark = div()
            .id("palette.watched")
            .flex_none()
            .tooltip(tentacle_gpui_kit::components::tip(i18n::tr("search:watched")))
            .child(icon(Icon::CheckCircleFill, px(16.0), p.accent));
        return Some(mark.into_any_element());
    }
    let progress = line.progress?;
    Some(
        div()
            .flex_none()
            .w(px(48.0))
            .h(px(4.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.fill_medium)
            .child(
                div()
                    .h_full()
                    .w(px(48.0 * (progress.min(100.0) / 100.0) as f32))
                    .rounded(theme::RADIUS_PILL)
                    .bg(p.accent),
            )
            .into_any_element(),
    )
}

/// Le titre que « Lire » lance : celui du moteur, ou la reprise montrée en grand.
fn to_play(target: &OmniboxTarget, line: &OmniboxLine) -> Option<String> {
    line.play_id.clone().or_else(|| match target {
        OmniboxTarget::Resume { item } => item.get("Id").and_then(|id| id.as_str()).map(str::to_owned),
        _ => None,
    })
}

impl Palette {
    /// Le socle d'une option : le survol la vise, le clic l'ouvre.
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
        (section, target): (OmniboxSection, &OmniboxTarget),
        line: &OmniboxLine,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = theme::palette();
        let shell = self.shell(index, cx);
        if order::in_chips(section) {
            return self.chip(shell, (index, section, line), cx);
        }
        let hero = index == 0 && matches!(section, OmniboxSection::Top | OmniboxSection::Resume);
        // Saisie vide, rien n'est visé : la première ligne se montre éclairée, comme elle s'ouvrirait.
        let lit = self.active == index as i64 || (hero && self.active < 0);
        let row = shell
            .flex()
            .items_center()
            .gap(px(15.0))
            .py(px(9.0))
            .px(px(12.0))
            .rounded(px(15.0))
            .when(lit, |row| row.bg(p.fill_medium));
        if section == OmniboxSection::All {
            let label = line.meta.first().map(said).unwrap_or_default();
            return row
                .min_h(px(52.0))
                .child(icon(Icon::MagnifyingGlass, px(18.0), p.accent))
                .child(
                    div()
                        .flex_1()
                        .truncate()
                        .text_size(px(15.0))
                        .line_height(px(22.0))
                        .font_weight(WEIGHT_650)
                        .text_color(p.text_primary)
                        .child(label),
                )
                .into_any_element();
        }
        let play = to_play(target, line).filter(|_| hero).map(|id| {
            let label = if line.progress.is_some() && !line.played {
                "search:resume"
            } else {
                "search:play"
            };
            Button::new("palette.play", i18n::tr(label))
                .variant(ButtonVariant::Play)
                .size(ButtonSize::Small)
                .icon(Icon::PlayFill)
                .on_click(cx.listener(move |palette, _: &gpui::ClickEvent, window, cx| {
                    cx.stop_propagation();
                    palette.play(id.clone(), window, cx);
                }))
        });
        row.children(thumb(index, line, hero))
            .child(super::text::texts(line, hero, self.terms()))
            .children(line.badge.as_ref().map(crate::titles::badge::media_badge))
            .children(watch_state(line))
            .children(play)
            .into_any_element()
    }
}
