//! Le bloc de CODE (une adresse à copier), l'IMAGE et sa légende, l'état VIDE d'une collection.
use gpui::{ClipboardItem, Context, Div, Stateful, div, prelude::*, px};
use tentacle_client::{ViewEmpty, ViewImage};
use tentacle_gpui_kit::components::{ButtonSize, ButtonVariant, IconButton, tip, toast};
use tentacle_gpui_kit::theme::{self, FONT_MONO, WEIGHT_MEDIUM};
use tentacle_gpui_kit::{Icon, icon, t};

use crate::pane::Pane;
use crate::parts::paragraphs;
use crate::{look, media};

impl Pane {
    /// Un bloc de code (une adresse à coller) : la police à chasse fixe, « Copier » à droite.
    pub(super) fn code_node(&mut self, key: &str, text: &str, copy: bool, _: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let mut block = div()
            .w_full()
            .px(px(14.0))
            .py(px(10.0))
            .flex()
            .items_center()
            .gap(px(12.0))
            .rounded(theme::RADIUS_MD)
            .bg(p.fill_subtle)
            .border_1()
            .border_color(p.border_subtle)
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .font_family(FONT_MONO)
                    .text_size(px(13.0))
                    .line_height(px(19.0))
                    .text_color(p.text_primary)
                    .child(paragraphs(text, 0.0, None)),
            );
        if copy {
            let copied = text.to_owned();
            block = block.child(
                div()
                    .id(look::id(key, "copy-tip"))
                    .tooltip(tip(t!("extensionViews:copy")))
                    .child(
                        IconButton::new(look::id(key, "copy"), Icon::Copy)
                            .size(ButtonSize::Small)
                            .on_click(move |_, _, cx| {
                                cx.write_to_clipboard(ClipboardItem::new_string(copied.clone()));
                                toast::show(cx, t!("extensionViews:copied"));
                            }),
                    ),
            );
        }
        block
    }

    /// Une image : toute la largeur (760 au plus), en 16:9, sa légende dessous.
    pub(super) fn image_node(
        &mut self,
        key: &str,
        image: &ViewImage,
        caption: Option<&str>,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let size = gpui::size(px(760.0), px(427.5));
        let mut block = div().w_full().max_w(px(760.0)).flex().flex_col().gap(px(8.0)).child(
            div()
                .w_full()
                .h(px(427.5))
                .rounded(theme::RADIUS_LG)
                .overflow_hidden()
                .child(media::image_box(look::id(key, "img"), image, size, cx).rounded(theme::RADIUS_LG)),
        );
        if let Some(caption) = caption {
            block = block.child(
                div()
                    .text_size(px(12.0))
                    .text_color(p.text_tertiary)
                    .child(caption.to_owned()),
            );
        }
        block
    }

    /// Rien à montrer : une icône, un titre, une phrase, un geste.
    pub(crate) fn empty_block(&mut self, key: &str, empty: &ViewEmpty, cx: &mut Context<Self>) -> Stateful<Div> {
        let p = theme::palette();
        // `EmptyState` de la référence : `py-16`, l'icône de 64 à l'encre effacée (une pellicule par défaut),
        // le titre 16 moyen, la phrase 14 sur 320 au plus, le geste en bouton CLAIR.
        let glyph = look::named_icon(empty.icon.as_deref(), 64.0, p.text_disabled)
            .unwrap_or_else(|| icon(Icon::FilmSlate, px(64.0), p.text_disabled));
        let mut block = div()
            .id(look::id(key, "empty"))
            .w_full()
            .py(px(64.0))
            .flex()
            .flex_col()
            .items_center()
            .text_center()
            .child(glyph)
            .child(
                div()
                    .mt(px(16.0))
                    .text_size(px(16.0))
                    .line_height(px(24.0))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(p.text_secondary)
                    .child(empty.title.clone()),
            );
        if let Some(text) = &empty.text {
            block = block.child(
                div()
                    .mt(px(6.0))
                    .max_w(px(320.0))
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(p.text_tertiary)
                    .child(text.clone()),
            );
        }
        if let Some(action) = &empty.action {
            let button = self.action_button_as(action, key, ButtonSize::Medium, ButtonVariant::Solid, cx);
            block = block.child(div().mt(px(20.0)).child(button));
        }
        block
    }
}
