//! Le CARROUSEL : la bannière d'un hub — une diapositive à la fois, d'après le héros de la
//! référence (`HeroSpotlight`) : le décor plein cadre (21:9, 480 au plus), le voile en paliers par
//! le bas et par la gauche, ses mots et ses gestes en blanc constant, les points en bas à droite ;
//! les flèches ne paraissent qu'au SURVOL (montées, jamais laissées à l'opacité 0). L'affiche n'est
//! dessinée que sans décor (un grand écran montre le décor). Rien ne tourne seul : au repos, aucune
//! image n'est redemandée.
use gpui::{Context, Div, Rgba, div, linear_color_stop, linear_gradient, prelude::*, px, relative, size};
use tentacle_client::ViewSlide;
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_EXTRABOLD};
use tentacle_gpui_kit::{Icon, icon};

use crate::pane::Pane;
use crate::{look, media};

/// `lg:aspect-[21/9] lg:max-h-[480px]` : à la largeur d'une page de bureau, la borne l'emporte.
const HEIGHT: f32 = 480.0;
/// `px-8 pb-8` : la marge des mots.
const PAD: f32 = 32.0;

/// Un calque de voile : un dégradé vertical de `top` à `bottom`, posé de `from` à `to` (fractions de
/// la hauteur, depuis le BAS) — la référence a trois arrêts, GPUI deux : trois calques jointifs.
fn band(from: f32, to: f32, top: Rgba, bottom: Rgba) -> Div {
    div()
        .absolute()
        .left_0()
        .right_0()
        .bottom(relative(from))
        .h(relative(to - from))
        .bg(linear_gradient(
            180.0,
            linear_color_stop(top, 0.0),
            linear_color_stop(bottom, 1.0),
        ))
}

impl Pane {
    fn slide_words(&mut self, slide: &ViewSlide, scope: &str, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let mut words = div().flex().flex_col();
        if !slide.badges.is_empty() {
            words = words.child(div().mb(px(8.0)).children(look::badges(&slide.badges)));
        }
        if let Some(eyebrow) = &slide.eyebrow {
            // `text-[11px] font-bold uppercase tracking-[0.14em]`.
            words = words.child(
                div()
                    .text_size(px(11.0))
                    .line_height(px(16.0))
                    .font_weight(WEIGHT_BOLD)
                    .text_color(p.on_media_secondary)
                    .child(eyebrow.to_uppercase()),
            );
        }
        // `mt-1 line-clamp-2 max-w-2xl text-5xl font-extrabold leading-tight`.
        words = words.child(
            div()
                .mt(px(4.0))
                .max_w(px(672.0))
                .text_size(px(48.0))
                .line_height(px(60.0))
                .font_weight(WEIGHT_EXTRABOLD)
                .text_color(p.on_media_primary)
                .line_clamp(2)
                .child(slide.title.clone()),
        );
        if let Some(subtitle) = &slide.subtitle {
            words = words.child(
                div()
                    .mt(px(8.0))
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .text_color(p.on_media_secondary)
                    .child(subtitle.clone()),
            );
        }
        if let Some(text) = &slide.text {
            // `mt-2 max-w-xl text-sm leading-relaxed line-clamp-2`.
            words = words.child(
                div()
                    .mt(px(8.0))
                    .max_w(px(576.0))
                    .text_size(px(14.0))
                    .line_height(px(22.75))
                    .text_color(p.on_media_secondary)
                    .line_clamp(2)
                    .child(text.clone()),
            );
        }
        if let Some(row) = self.action_row(&slide.actions, scope, cx) {
            words = words.child(row.mt(px(16.0)));
        }
        words
    }

    pub(super) fn carousel_node(&mut self, key: &str, slides: &[ViewSlide], cx: &mut Context<Self>) -> Div {
        if slides.is_empty() {
            return div();
        }
        let p = theme::palette();
        let index = self.ui.slide.get(key).copied().unwrap_or(0).min(slides.len() - 1);
        let slide = &slides[index];
        let scope = format!("{key}/{}", slide.id);
        let hover_key = format!("{key}/hero");
        let hovered = self.ui.hovered.as_deref() == Some(hover_key.as_str());
        let words = self.slide_words(slide, &scope, cx);
        // Sans décor, l'affiche tient lieu d'image (à gauche des mots).
        let poster = slide
            .backdrop
            .is_none()
            .then_some(slide.poster.as_ref())
            .flatten()
            .map(|poster| {
                div()
                    .flex_none()
                    .w(px(150.0))
                    .h(px(225.0))
                    .rounded(theme::RADIUS_LG)
                    .overflow_hidden()
                    .child(
                        media::image_box(look::id(&scope, "poster"), poster, size(px(150.0), px(225.0)), cx)
                            .rounded(theme::RADIUS_LG),
                    )
            });

        // `rounded-3xl bg-surface-1 ring-1 ring-border-subtle`.
        let mut frame = div()
            .id(look::id(key, "carousel"))
            .relative()
            .w_full()
            .h(px(HEIGHT))
            .rounded(theme::RADIUS_3XL)
            .overflow_hidden()
            .bg(p.surface_1)
            .border_1()
            .border_color(p.border_subtle);
        if let Some(backdrop) = &slide.backdrop {
            frame = frame.child(
                div().absolute().inset_0().child(
                    media::image_box(look::id(&scope, "backdrop"), backdrop, size(px(1376.0), px(HEIGHT)), cx)
                        .rounded(theme::RADIUS_3XL),
                ),
            );
        }
        // Le voile de la référence : par le bas `surface-0 0 %, scrim .55 45 %, scrim .1 80 %`, puis
        // par la gauche `scrim .7 0 % → transparent 60 %`.
        let scrim = theme::scrim_media;
        frame = frame
            .child(band(0.0, 0.45, scrim(0.55), p.surface_0))
            .child(band(0.45, 0.8, scrim(0.1), scrim(0.55)))
            .child(band(0.8, 1.0, scrim(0.1), scrim(0.1)))
            .child(
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .left_0()
                    .w(relative(0.6))
                    .bg(linear_gradient(
                        90.0,
                        linear_color_stop(scrim(0.7), 0.0),
                        linear_color_stop(scrim(0.0), 1.0),
                    )),
            )
            .child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom_0()
                    .px(px(PAD))
                    .pb(px(PAD))
                    .flex()
                    .items_end()
                    .gap(px(24.0))
                    .children(poster)
                    .child(words),
            );
        let frame = self.clickable(frame, &scope, slide.open.as_ref(), cx);
        let hover_listener = hover_key;
        let root = div()
            .id(look::id(key, "hero"))
            .relative()
            .w_full()
            .on_hover(cx.listener(move |pane, over: &bool, _, cx| {
                let now = pane.ui.hovered.as_deref() == Some(hover_listener.as_str());
                if *over != now {
                    pane.ui.hovered = over.then(|| hover_listener.clone());
                    cx.notify();
                }
            }))
            .child(frame);
        if slides.len() < 2 {
            return div().w_full().child(root);
        }
        let count = slides.len();
        let root = root.child(self.slide_dots(key, index, count, cx));
        let root = if hovered {
            root.child(
                self.slide_arrow(key, "prev", Icon::CaretLeftBold, (index + count - 1) % count, cx)
                    .left(px(12.0)),
            )
            .child(
                self.slide_arrow(key, "next", Icon::CaretRightBold, (index + 1) % count, cx)
                    .right(px(12.0)),
            )
        } else {
            root
        };
        div().w_full().child(root)
    }

    /// Une flèche : la diapositive voisine (elle boucle) — `h-11 w-11`, voile `.45`.
    fn slide_arrow(
        &self,
        key: &str,
        side: &'static str,
        glyph: Icon,
        to: usize,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let owner = key.to_owned();
        div()
            .id(look::id(key, side))
            .absolute()
            .top(px(HEIGHT / 2.0 - 22.0))
            .size(px(44.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .bg(theme::scrim_media(0.45))
            .cursor_pointer()
            .hover(|style| style.bg(theme::scrim_media(0.7)))
            .child(icon(glyph, px(20.0), theme::palette().on_media_primary))
            .on_click(cx.listener(move |pane, _, _, cx| {
                cx.stop_propagation();
                pane.ui.slide.insert(owner.clone(), to);
                cx.notify();
            }))
    }

    /// Les points, en bas à droite (`bottom-6 right-7`) : des traits fins, des cibles de 24.
    fn slide_dots(&self, key: &str, index: usize, count: usize, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let mut dots = div().absolute().bottom(px(24.0)).right(px(28.0)).flex();
        for dot in 0..count {
            let owner = key.to_owned();
            let on = dot == index;
            dots = dots.child(
                div()
                    .id(look::id(key, &format!("dot-{dot}")))
                    .h(px(24.0))
                    .px(px(3.0))
                    .flex()
                    .items_center()
                    .cursor_pointer()
                    .child(
                        div()
                            .h(px(6.0))
                            .w(px(if on { 24.0 } else { 6.0 }))
                            .rounded(theme::RADIUS_PILL)
                            .bg(if on { p.on_media_primary } else { p.on_media_muted }),
                    )
                    .on_click(cx.listener(move |pane, _, _, cx| {
                        cx.stop_propagation();
                        pane.ui.slide.insert(owner.clone(), dot);
                        cx.notify();
                    })),
            );
        }
        dots
    }
}
