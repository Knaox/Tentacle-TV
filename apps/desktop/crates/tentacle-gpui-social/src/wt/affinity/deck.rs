//! LA PILE de groupe — `AffinityDeckView.tsx` et `AffinityHeader.tsx` : ce qu'on swipe (type,
//! taille, « Changer »), « Quitter », qui swipe (chaque membre et ce qu'il a jugé), le fait du
//! groupe au-dessus des cartes, la pile (la carte du dessus, deux derrière), les trois boutons
//! (pas pour moi · annuler · j'aime) et l'aide ; le squelette, l'erreur, « Vous avez tout vu ».
use gpui::{AnyElement, Context, Div, Window, canvas, div, prelude::*, px};
use tentacle_client::{WtAffinityIntent, WtAffinityModalView, WtAffinityView};
use tentacle_gpui_kit::components::{self, Button, ButtonSize, TitleSize, skeleton};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, i18n, icon, t};

use super::Affinity;
use super::card::{RADIUS, face};
use super::chrome::{accent_round, controls, header};
use super::motion::DeckMotion;

/// `CARD_WIDTH` dans la modale : `max(13rem, min(22rem, (100dvh − 24rem) × 2/3))`.
pub fn card_width(window: &Window) -> f32 {
    let height = f32::from(window.viewport_size().height);
    ((height - 384.0) * 2.0 / 3.0).clamp(208.0, 352.0)
}

fn stack(view: &WtAffinityView, affinity: &Affinity, width: f32, cx: &mut Context<Affinity>) -> Div {
    let (motion, top_place) = (&affinity.motion, &affinity.top_place);
    let height = width * 1.5;
    let mut stack = div().relative().w(px(width)).h(px(height));
    for (depth, card) in view.deck.cards.iter().enumerate().rev() {
        let key = card.get("key").and_then(serde_json::Value::as_str).unwrap_or_default();
        let (opacity, entering) = motion.entrance(key, depth);
        let apparent = motion.depth(depth);
        let scale = entering.unwrap_or(1.0 - 0.05 * apparent);
        let (w, h) = (width * scale, height * scale);
        let top = depth == 0;
        let (dx, dy) = if top { motion.top_offset() } else { (0.0, 0.0) };
        let drag = top.then_some((dx, dy)).filter(|_| motion.drag.is_some());
        let mut slot = div()
            .id(("affinity-card", depth))
            .children(top.then(|| bench::probe("affinity.card.top")).flatten())
            .absolute()
            .left(px((width - w) / 2.0 + dx))
            .top(px((height - h) / 2.0 + apparent * 12.0 + dy))
            .opacity(opacity)
            .child(face(card, w, drag));
        if top {
            // Sa place dans la fenêtre : un clic ouvre sa page DEPUIS elle (`open_card`).
            let place = top_place.clone();
            slot = slot
                .child(
                    canvas(move |bounds, _, _| place.set(Some(bounds)), |_, _, _, _| {})
                        .absolute()
                        .size_full(),
                )
                .cursor_grab()
                .on_mouse_down(
                    gpui::MouseButton::Left,
                    cx.listener(|affinity, event: &gpui::MouseDownEvent, _, cx| {
                        let (x, y) = (f32::from(event.position.x), f32::from(event.position.y));
                        affinity.motion.drag = Some(super::motion::Drag::at(x, y));
                        cx.notify();
                    }),
                );
        }
        stack = stack.child(slot);
    }
    for leaving in &motion.leaving {
        let (x, y, opacity) = DeckMotion::leaving_at(leaving);
        stack = stack.child(div().absolute().left(px(x)).top(px(y)).opacity(opacity).child(face(
            &leaving.card,
            width,
            None,
        )));
    }
    stack
}

fn centered_state(glyph: Div, title: String, body: Option<String>, action: AnyElement) -> Div {
    let p = theme::palette();
    div()
        .max_w(px(384.0))
        .py(px(40.0))
        .flex()
        .flex_col()
        .items_center()
        .text_center()
        .child(glyph)
        .child(
            div()
                .mt(px(16.0))
                .child(components::title(title, TitleSize::D2).max_width(px(380.0)).lines(2)),
        )
        .children(body.map(|body| {
            div()
                .mt(px(6.0))
                .text_size(px(15.0))
                .line_height(px(22.0))
                .text_color(p.text_secondary)
                .child(body)
        }))
        .child(div().mt(px(20.0)).child(action))
}

pub fn render(view: &WtAffinityView, affinity: &Affinity, window: &mut Window, cx: &mut Context<Affinity>) -> Div {
    let p = theme::palette();
    let width = card_width(window);
    let window_width = f32::from(window.viewport_size().width);
    let deck = &view.deck;
    let body: AnyElement = if deck.loading {
        skeleton("affinity-skeleton", px(width), px(width * 1.5), px(RADIUS)).into_any_element()
    } else if deck.error {
        centered_state(
            div().child(icon(Icon::WarningCircle, px(32.0), p.status_warning)),
            t!("swipe:errorTitle"),
            None,
            Button::new("affinity-retry", t!("swipe:retry"))
                .on_click(cx.listener(|affinity, _, _, cx| affinity.ask(WtAffinityIntent::Retry, cx)))
                .into_any_element(),
        )
        .into_any_element()
    } else if deck.empty {
        centered_state(
            accent_round(Icon::Confetti, 56.0, 24.0),
            t!("watchTogether:affinityEmptyTitle"),
            Some(t!("watchTogether:affinityEmptyBody")),
            Button::new("affinity-other-kind", t!("watchTogether:affinityOtherKind"))
                .size(ButtonSize::Small)
                .on_click(cx.listener(|affinity, _, _, cx| {
                    affinity.ask(
                        WtAffinityIntent::Show {
                            view: WtAffinityModalView::Kinds,
                        },
                        cx,
                    )
                }))
                .into_any_element(),
        )
        .into_any_element()
    } else {
        stack(view, affinity, width, cx).into_any_element()
    };
    let saved = deck.save_failed.then(|| {
        div()
            .id("affinity-save-failed")
            .max_w(px(384.0))
            .px(px(16.0))
            .py(px(10.0))
            .rounded(theme::RADIUS_LG)
            .bg(p.status_warning_bg)
            .text_size(px(13.0))
            .text_color(p.status_warning_fg)
            .cursor_pointer()
            .child(i18n::tr("swipe:saveFailed"))
            .on_click(cx.listener(|affinity, _, _, cx| affinity.ask(WtAffinityIntent::SaveFailedDismiss, cx)))
    });
    div().flex().flex_col().min_h_0().child(header(view, cx)).child(
        div()
            .relative()
            .flex()
            .flex_col()
            .min_h_0()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(16.0))
                    .px(px(20.0))
                    .pb(px(20.0))
                    .pt(px(12.0))
                    .child(body)
                    .children(saved)
                    .when(!deck.error && (!deck.empty || deck.can_undo), |column| {
                        column.child(controls(view, window_width, cx))
                    })
                    .child(
                        div()
                            .max_w(px(384.0))
                            .text_center()
                            .text_size(px(13.0))
                            .line_height(px(19.0))
                            .text_color(p.text_tertiary)
                            .child(t!("watchTogether:affinityHint")),
                    ),
            )
            // En DERNIER : GPUI peint dans l'ordre des enfants, et l'affiche passait sur ce qu'on vient de dire.
            .child(super::modal::notice(view)),
    )
}
