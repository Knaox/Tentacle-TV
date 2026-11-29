//! L'EN-TÊTE d'un titre ou d'une page (`header`) : avec un fond (`backdrop`), une BANNIÈRE — l'image,
//! le voile qui l'assombrit par le bas, l'affiche, le titre et ses faits posés dessus, en blanc
//! constant (c'est l'image qui commande le contraste) ; sans fond, l'affiche et les mots sur la page.
use gpui::{Context, Div, Stateful, div, linear_color_stop, linear_gradient, prelude::*, px, relative, size};
use tentacle_client::{ViewAction, ViewNode};
use tentacle_gpui_kit::theme::{self, FONT_DISPLAY, WEIGHT_EXTRABOLD, WEIGHT_MEDIUM};

use crate::pane::Pane;
use crate::{look, media};

const BANNER_HEIGHT: f32 = 380.0;
/// La bannière d'une feuille plein cadre : plus haute, sans coins (la feuille la découpe).
const HERO_HEIGHT: f32 = 460.0;

impl Pane {
    pub(super) fn header_node(&mut self, key: &str, node: &ViewNode, cx: &mut Context<Self>) -> Stateful<Div> {
        let ViewNode::Header {
            title,
            subtitle,
            image,
            backdrop,
            meta,
            text,
            badges,
            logos,
            open,
            actions,
            ..
        } = node
        else {
            return div().id(look::id(key, "header"));
        };
        let p = theme::palette();
        let on_media = backdrop.is_some();
        // En tête d'une feuille plein cadre : la bannière touche ses bords et se fond dans son fond.
        let hero = self.ui.hero && key == "n.0" && on_media;
        let (banner_height, banner_radius) = if hero {
            (HERO_HEIGHT, px(0.0))
        } else {
            (BANNER_HEIGHT, theme::RADIUS_2XL)
        };
        let (ink, soft) = if on_media {
            (p.on_media_primary, p.on_media_secondary)
        } else {
            (p.text_primary, p.text_secondary)
        };
        let mut words = div().min_w_0().flex_1().flex().flex_col().gap(px(8.0)).child(
            div()
                .font_family(FONT_DISPLAY)
                .text_size(px(if hero { 44.0 } else { 36.0 }))
                .line_height(px(if hero { 50.0 } else { 42.0 }))
                .font_weight(WEIGHT_EXTRABOLD)
                .text_color(ink)
                .child(title.clone()),
        );
        if let Some(subtitle) = subtitle {
            words = words.child(div().text_size(px(16.0)).text_color(soft).child(subtitle.clone()));
        }
        if let Some(line) = look::meta_line(meta) {
            words = words.child(
                div()
                    .text_size(px(14.0))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(soft)
                    .child(line),
            );
        }
        let mut marks = div().flex().flex_wrap().items_center().gap(px(10.0));
        let mut marked = false;
        if let Some(row) = look::badges(badges) {
            marks = marks.child(row);
            marked = true;
        }
        if let Some(row) = media::logos(key, logos, 24.0, 6, cx) {
            marks = marks.child(row);
            marked = true;
        }
        if marked {
            words = words.child(marks);
        }
        if let Some(text) = text {
            words = words.child(
                div()
                    .max_w(px(720.0))
                    .text_size(px(15.0))
                    .line_height(px(23.0))
                    .text_color(soft)
                    .line_clamp(4)
                    .child(text.clone()),
            );
        }
        if let Some(row) = self.action_row(actions, key, cx) {
            words = words.child(row.mt(px(8.0)));
        }
        let poster = image.as_ref().map(|image| {
            let (width, height) = match (hero, on_media) {
                (true, _) => (172.0, 258.0),
                (_, true) => (140.0, 210.0),
                _ => (180.0, 270.0),
            };
            div()
                .flex_none()
                .w(px(width))
                .h(px(height))
                .rounded(theme::RADIUS_LG)
                .overflow_hidden()
                .shadow(theme::elev_2())
                .child(
                    media::image_box(look::id(key, "poster"), image, size(px(width), px(height)), cx)
                        .rounded(theme::RADIUS_LG),
                )
        });
        let content = div()
            .w_full()
            .flex()
            .items_end()
            .gap(px(24.0))
            .children(poster)
            .child(words);
        let frame = div().id(look::id(key, "header")).w_full();
        let frame = match backdrop {
            Some(backdrop) => {
                let stop = |alpha: f32, at: f32| linear_color_stop(theme::scrim_media(alpha), at);
                frame
                    .relative()
                    .h(px(banner_height))
                    .rounded(banner_radius)
                    .overflow_hidden()
                    .child(
                        div().absolute().inset_0().child(
                            media::image_box(
                                look::id(key, "backdrop"),
                                backdrop,
                                size(px(1280.0), px(banner_height)),
                                cx,
                            )
                            .rounded(banner_radius),
                        ),
                    )
                    // Le voile : rien en haut, presque noir en bas (deux calques : GPUI ne sait que deux arrêts).
                    .child(
                        div()
                            .absolute()
                            .top_0()
                            .left_0()
                            .right_0()
                            .h(relative(0.4))
                            .rounded_t(banner_radius)
                            .bg(linear_gradient(180.0, stop(0.05, 0.0), stop(0.3, 1.0))),
                    )
                    .child(
                        div()
                            .absolute()
                            .bottom_0()
                            .left_0()
                            .right_0()
                            .h(relative(0.6))
                            .rounded_b(banner_radius)
                            .bg(linear_gradient(180.0, stop(0.3, 0.0), stop(0.92, 1.0))),
                    )
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .bottom_0()
                            .p(px(28.0))
                            .child(content),
                    )
            }
            None => frame.child(content),
        };
        self.clickable(frame, key, open.as_deref(), cx)
    }

    /// Rend un bloc cliquable par son geste `open` (toute la bannière, toute la ligne).
    pub(crate) fn clickable(
        &mut self,
        block: Stateful<Div>,
        scope: &str,
        open: Option<&ViewAction>,
        cx: &mut Context<Self>,
    ) -> Stateful<Div> {
        let Some(open) = open.filter(|open| !open.disabled) else {
            return block;
        };
        let (open, scope) = (open.clone(), scope.to_owned());
        block.cursor_pointer().on_click(cx.listener(move |pane, _, _, cx| {
            pane.act(&open, &scope, Default::default(), None, cx);
        }))
    }
}
