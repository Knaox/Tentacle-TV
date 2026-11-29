//! CE QUE MONTRE « Affiner » — `SwipeHeader`, `SwipeStack`, `SwipeControls`,
//! `SwipeShortcutsLegend`, `SwipeStates` : la phrase et les compteurs, la pile (la carte du
//! dessus, deux derrière, réduites de 5 % et descendues de 12 par rang), les cinq boutons, la
//! légende du clavier ; le squelette, l'erreur, la pile vide, l'avis « bibliothèque seulement ».
use gpui::{AnyElement, Context, SharedString, Window, div, prelude::*, px};
use tentacle_client::SwipeVerdict;
use tentacle_gpui_kit::components::{self, Button, ButtonVariant};
use tentacle_gpui_kit::theme::{self, TextScaleExt, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, icon, route};

use super::RefinePage;
use super::card::{RADIUS, face};
use super::chrome::{LIKE, NOPE, card_width, control, header, legend};
use super::session::key_of;

impl RefinePage {
    fn stack(&mut self, width: f32, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (dx, dy) = self.top_offset(window, cx);
        let cards: Vec<_> = self.deck.queue.iter().take(3).collect();
        let height = width * 1.5;
        let mut stack = div().relative().w(px(width)).h(px(height));
        // Du fond vers le dessus : la carte de rang `depth` réduite de 5 % et descendue de 12.
        for (depth, card) in cards.iter().enumerate().rev() {
            let scale = 1.0 - depth as f32 * 0.05;
            let (w, h) = (width * scale, height * scale);
            let verso = self.versos.get(&key_of(card)).and_then(Option::as_ref);
            // La carte du dessus suit le glissé (ou son envol), ses tampons dessus ; on la saisit.
            let (x, y) = if depth == 0 { (dx as f32, dy as f32) } else { (0.0, 0.0) };
            stack = stack.child(
                div()
                    .absolute()
                    .left(px((width - w) / 2.0 + x))
                    .top(px((height - h) / 2.0 + depth as f32 * 12.0 + y))
                    .child(face(card, verso, depth == 0, self.info_open, w))
                    .children((depth == 0).then(|| super::drag::stamps((dx, dy))).flatten())
                    .children((depth == 0).then(|| self.info_button(cx)))
                    .when(depth == 0, |top| {
                        top.on_mouse_down(
                            gpui::MouseButton::Left,
                            cx.listener(|page, event: &gpui::MouseDownEvent, _, cx| page.drag_start(event, cx)),
                        )
                    }),
            );
        }
        stack.into_any_element()
    }

    /// ⓘ (`absolute bottom-4 right-4 h-11 w-11`, voile noir à 60 %, liseré blanc à 25 %) : le synopsis.
    fn info_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let black = |a: f32| gpui::Rgba {
            r: 0.0,
            g: 0.0,
            b: 0.0,
            a,
        };
        div()
            .id("refine-info")
            // `title={infoOpen ? t("hideInfo") : t("showInfo")}` (H-6).
            .tooltip(tentacle_gpui_kit::components::tip(i18n::tr(if self.info_open {
                "swipe:hideInfo"
            } else {
                "swipe:showInfo"
            })))
            .absolute()
            .bottom(px(16.0))
            .right(px(16.0))
            .size(px(44.0))
            .flex()
            .items_center()
            .justify_center()
            .rounded(theme::RADIUS_PILL)
            .border_1()
            .border_color(gpui::Rgba {
                r: 1.0,
                g: 1.0,
                b: 1.0,
                a: 0.25,
            })
            .bg(black(0.6))
            .hover(move |style| style.bg(black(0.8)))
            .cursor_pointer()
            .child(icon(Icon::Info, px(20.0), theme::hex(0xFFFFFF)))
            // L'appui ne saisit pas la carte (le glissé part de `on_mouse_down`).
            .on_mouse_down(gpui::MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|page, _, _, cx| {
                page.info_open = !page.info_open;
                cx.notify();
            }))
    }

    pub(super) fn body(&mut self, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let p = theme::palette();
        // En connexion directe la pile ne sort pas de la bibliothèque : l'avis le dit, sans parler de clé TMDB (F-22).
        let direct =
            tentacle_gpui_kit::session::view(cx).is_some_and(|view| view.mode == tentacle_client::SessionMode::Direct);
        let width = card_width(window, self.tmdb && !direct);
        let empty = self.deck.loaded && self.deck.queue.is_empty();
        let top = !self.deck.queue.is_empty();
        let main: AnyElement = if self.failed {
            div()
                .py(px(64.0))
                .flex()
                .flex_col()
                .items_center()
                .child(icon(Icon::WarningCircle, px(32.0), p.status_warning))
                .child(
                    div()
                        .mt(px(16.0))
                        .text_scale(theme::HEADING_2)
                        .text_color(p.text_primary)
                        .child(i18n::tr("swipe:errorTitle")),
                )
                .child(
                    div().mt(px(24.0)).child(
                        Button::new("refine.retry", i18n::tr("swipe:retry"))
                            .variant(ButtonVariant::Soft)
                            .on_click(cx.listener(|page, _: &gpui::ClickEvent, _, cx| {
                                page.failed = false;
                                page.refill(cx);
                            })),
                    ),
                )
                .into_any_element()
        } else if !self.deck.loaded {
            components::skeleton("refine-skeleton", px(width), px(width * 1.5), px(RADIUS)).into_any_element()
        } else if empty {
            div()
                .max_w(px(448.0))
                .py(px(64.0))
                .flex()
                .flex_col()
                .items_center()
                .text_center()
                .child(
                    div()
                        .size(px(64.0))
                        .rounded(theme::RADIUS_PILL)
                        .bg(theme::cta_brand_gradient())
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon(Icon::Sparkle, px(28.0), theme::hex(0xFFFFFF))),
                )
                .child(
                    div()
                        .mt(px(20.0))
                        .text_scale(theme::HEADING_2)
                        .text_color(p.text_primary)
                        .child(i18n::tr("swipe:emptyTitle")),
                )
                .child(
                    div()
                        .mt(px(8.0))
                        .text_color(p.text_secondary)
                        .child(i18n::tr("swipe:emptyBody")),
                )
                .child(
                    div().mt(px(24.0)).child(
                        Button::new("refine.backToReco", i18n::tr("swipe:emptyCta"))
                            .variant(ButtonVariant::Solid)
                            .on_click(|_, _, cx| route::replace(crate::reco::switch::RECO_PATH, cx)),
                    ),
                )
                .into_any_element()
        } else {
            self.stack(width, window, cx)
        };
        let undo = !self.deck.history.is_empty();
        let judge = |verdict: Option<SwipeVerdict>| {
            cx.listener(move |page: &mut RefinePage, _: &gpui::ClickEvent, _, cx| page.judge(verdict, cx))
        };
        let controls = (!self.failed && (!empty || undo)).then(|| {
            div()
                .flex()
                .items_start()
                .justify_center()
                .gap(px(12.0))
                .child(
                    control(
                        "refine.undo",
                        i18n::tr("swipe:undoShort"),
                        Icon::ArrowCounterClockwiseBold,
                        false,
                        p.text_secondary,
                        undo,
                    )
                    .on_click(judge(None)),
                )
                .child(
                    control(
                        "refine.dislike",
                        i18n::tr("swipe:dislike"),
                        Icon::XBold,
                        true,
                        theme::hex(NOPE),
                        top,
                    )
                    .on_click(judge(Some(SwipeVerdict::Dislike))),
                )
                .child(
                    control(
                        "refine.superlike",
                        i18n::tr("swipe:superlike"),
                        Icon::StarFill,
                        true,
                        theme::hex(0xFFFFFF),
                        top,
                    )
                    .on_click(judge(Some(SwipeVerdict::Superlike))),
                )
                .child(
                    control(
                        "refine.like",
                        i18n::tr("swipe:like"),
                        Icon::HeartFill,
                        true,
                        theme::hex(LIKE),
                        top,
                    )
                    .on_click(judge(Some(SwipeVerdict::Like))),
                )
                .child(
                    control(
                        "refine.skip",
                        i18n::tr("swipe:skip"),
                        Icon::SkipForwardBold,
                        false,
                        p.text_secondary,
                        top,
                    )
                    .on_click(judge(Some(SwipeVerdict::Skip))),
                )
        });
        let notice = (!self.tmdb || direct).then(|| {
            div()
                .w_full()
                .max_w(px(576.0))
                .flex()
                .items_start()
                .gap(px(12.0))
                .px(px(16.0))
                .py(px(12.0))
                .rounded(px(16.0))
                .border_1()
                .border_color(p.border_subtle)
                .bg(p.fill_subtle)
                .text_size(px(14.0))
                .child(icon(Icon::BookOpen, px(18.0), p.brand_light))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .font_weight(WEIGHT_SEMIBOLD)
                                .text_color(p.text_primary)
                                .child(i18n::tr("swipe:libraryOnlyTitle")),
                        )
                        .child(
                            div()
                                .mt(px(2.0))
                                .text_color(p.text_secondary)
                                // En connexion directe, aucune clé TMDB n'est en cause (F-22).
                                .child(i18n::tr(if direct {
                                    "swipe:libraryOnlyBodyDirect"
                                } else {
                                    "swipe:libraryOnlyBody"
                                })),
                        ),
                )
        });
        let failed_save = self.save_failed.then(|| {
            div()
                .px(px(16.0))
                .py(px(8.0))
                .rounded(px(12.0))
                .border_1()
                .border_color(p.danger_border)
                .bg(p.status_error_bg)
                .text_size(px(14.0))
                .text_color(p.status_error_fg)
                .child(i18n::tr("swipe:saveFailed"))
        });
        let root = div().id(SharedString::from("refine-body"));
        super::drag::listeners(root, width, cx)
            .children(bench::probe("refine"))
            .w_full()
            .max_w(px(896.0))
            .px(theme::ROW_GUTTER_DESKTOP)
            .pt(px(8.0))
            .pb(px(40.0))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(16.0))
            .child(header(self))
            .children(notice)
            .child(main)
            .children(failed_save)
            .children(controls)
            .child(legend())
            .into_any_element()
    }
}
