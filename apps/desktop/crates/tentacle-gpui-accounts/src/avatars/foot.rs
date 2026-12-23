//! Le PIED de la galerie : le récit du personnage désigné (nom, collection, histoire), puis les
//! boutons « Pas maintenant » / « Annuler » et « Choisir … » (ceux du kit).
use gpui::{Context, Div, ImageSource, ParentElement, Styled, div, img, px};
use tentacle_gpui_kit::components::{Button, ButtonVariant, TitleSize, modal, title};
use tentacle_gpui_kit::{i18n, t, theme};

use super::assets::thumb;
use super::gallery::{Gallery, GalleryMode};

impl Gallery {
    /// Le récit au pied : le personnage survolé, sinon le désigné, sinon le compte.
    pub(super) fn story(&self) -> Div {
        let p = theme::palette();
        let shown = self.preview.clone().or_else(|| self.chosen.clone());
        let portrait = div()
            .size(px(72.0))
            .flex_none()
            .flex()
            .items_center()
            .justify_center()
            .overflow_hidden()
            .rounded(px(18.0))
            .text_size(px(24.0))
            .line_height(px(32.0))
            .font_weight(theme::WEIGHT_BOLD)
            .text_color(p.text_primary);
        let (portrait, name, line) = match shown {
            Some(id) => (
                portrait.children(thumb(&id).map(|image| img(ImageSource::Image(image)).size_full().rounded(px(18.0)))),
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
                    .child(title(name, TitleSize::D3).max_width(px(360.0)).color(p.text_primary))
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
                    .gap(px(10.0))
                    .child(
                        Button::new("avatars.dismiss", dismiss)
                            .variant(ButtonVariant::Soft)
                            .on_click(|_, _, cx| modal::close(cx)),
                    )
                    .child(
                        Button::new("avatars.choose", choose)
                            .variant(ButtonVariant::Solid)
                            .disabled(self.chosen.is_none() || self.busy)
                            .on_click(cx.listener(|view, _, _, cx| view.apply(cx))),
                    ),
            )
    }
}
