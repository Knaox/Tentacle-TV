//! Le PIED de la galerie : le récit du personnage désigné (nom, collection, histoire), puis les
//! boutons « Pas maintenant » / « Annuler » et « Choisir … » (`sheet_button`).
use gpui::{Context, Div, ImageSource, ParentElement, Styled, div, img, prelude::*, px};
use tentacle_gpui_kit::components::modal;
use tentacle_gpui_kit::{bench, i18n, t, theme};

use super::assets::thumb;
use super::gallery::{Gallery, GalleryMode};

impl Gallery {
    /// Le récit au pied : le personnage survolé, sinon le désigné, sinon le compte.
    pub(super) fn story(&self) -> Div {
        let p = theme::palette();
        let shown = self.preview.clone().or_else(|| self.chosen.clone());
        let portrait = div()
            .size(px(64.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .rounded(theme::RADIUS_PILL)
            .text_size(px(24.0))
            .line_height(px(32.0))
            .font_weight(theme::WEIGHT_BOLD)
            .text_color(p.text_primary);
        let (portrait, title, line) = match shown {
            Some(id) => (
                portrait.children(
                    thumb(&id).map(|image| img(ImageSource::Image(image)).size_full().rounded(theme::RADIUS_PILL)),
                ),
                i18n::tr(&format!("avatars:characters.{id}.name")),
                i18n::tr(&format!("avatars:characters.{id}.story")),
            ),
            None => {
                let initial: String = self
                    .account_name
                    .trim()
                    .chars()
                    .next()
                    .map_or_else(|| "?".to_owned(), |first| first.to_uppercase().collect());
                (
                    portrait.bg(p.surface_3).child(initial),
                    self.account_name.to_string(),
                    t!("avatars:pickHint"),
                )
            }
        };
        div()
            .min_w_0()
            .flex_1()
            .flex()
            .items_center()
            .gap(px(16.0))
            .child(portrait)
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(
                        div()
                            .truncate()
                            .text_size(px(16.0))
                            .line_height(px(24.0))
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .text_color(p.text_primary)
                            .child(title),
                    )
                    .child(
                        div()
                            .mt(px(2.0))
                            .line_clamp(2)
                            .text_size(px(14.0))
                            .line_height(px(19.25))
                            .text_color(p.text_tertiary)
                            .child(line),
                    ),
            )
    }

    pub(super) fn footer(&self, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let chosen_name = self
            .chosen
            .as_ref()
            .map(|id| i18n::tr(&format!("avatars:characters.{id}.name")));
        let choose = if self.busy {
            t!("avatars:applying")
        } else {
            match chosen_name {
                Some(name) => t!("avatars:choose", name = name),
                None => t!("avatars:chooseIdle"),
            }
        };
        let dismiss = if self.mode == GalleryMode::Invite {
            t!("avatars:notNow")
        } else {
            t!("avatars:cancel")
        };
        div()
            .px(px(24.0))
            .py(px(16.0))
            .flex()
            .items_center()
            .gap(px(16.0))
            .border_t_1()
            .border_color(p.border_subtle)
            .child(self.story())
            .child(
                div()
                    .flex()
                    .flex_none()
                    .justify_end()
                    .gap(px(8.0))
                    .child(sheet_button("avatars.dismiss", dismiss, false, false).on_click(|_, _, cx| modal::close(cx)))
                    .child({
                        let disabled = self.chosen.is_none() || self.busy;
                        let button = sheet_button("avatars.choose", choose, true, disabled).min_w(px(144.0));
                        if disabled {
                            button
                        } else {
                            button.on_click(cx.listener(|view, _, _, cx| view.apply(cx)))
                        }
                    }),
            )
    }
}

/// Un bouton du pied (`.btn` de 40) : `btn-soft`, ou `btn-solid` (`solid`).
fn sheet_button(id: &'static str, label: String, solid: bool, disabled: bool) -> gpui::Stateful<Div> {
    let p = theme::palette();
    let (rest, hover, ink) = if solid {
        (p.cta_primary_bg, p.cta_primary_bg_hover, p.cta_primary_fg)
    } else {
        (p.fill_soft, p.fill_strong, p.text_primary)
    };
    let base = div()
        .id(id)
        .relative()
        .children(bench::probe(id))
        .h(px(40.0))
        .px(px(18.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .text_size(px(14.0))
        .line_height(px(14.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .whitespace_nowrap()
        .child(label);
    if disabled {
        // `opacity: 0.45` du groupe : le fond à 45 %, le libellé composé sur la feuille.
        return base
            .bg(gpui::Rgba {
                a: rest.a * 0.45,
                ..rest
            })
            .text_color(crate::paint::blend(ink, p.surface_modal, 0.45))
            .cursor(gpui::CursorStyle::OperationNotAllowed);
    }
    base.bg(rest)
        .text_color(ink)
        .cursor_pointer()
        .hover(move |style| style.bg(hover))
}
