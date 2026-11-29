//! L'HABILLAGE de la pile de groupe — `AffinityHeader.tsx` (ce qu'on swipe, « Changer »,
//! « Quitter », qui swipe et ce qu'il a jugé) et `SwipeControls` à deux verdicts (pas pour moi ·
//! annuler · j'aime) ; le rond d'icône à teinte douce des vues de l'affinité.
use gpui::{Context, Div, div, prelude::*, px};
use tentacle_client::{SwipeVerdict, WtAffinityIntent, WtAffinityModalView, WtAffinityView};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::theme::{self, TextScaleExt, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, icon, t};

use super::{Affinity, said};
use crate::wt::rows;

/// Les teintes que la référence écrit en dur (emerald-400, rose-400).
const LIKE: u32 = 0x34D399;
const NOPE: u32 = 0xFB7185;

/// Le rond d'icône à fond de teinte douce (`rounded-pill bg-accent-soft text-accent`).
pub fn accent_round(glyph: Icon, side: f32, glyph_size: f32) -> Div {
    let p = theme::palette();
    div()
        .size(px(side))
        .flex_none()
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(p.accent_soft)
        .child(icon(glyph, px(glyph_size), p.accent))
}

pub fn header(view: &WtAffinityView, cx: &mut Context<Affinity>) -> Div {
    let p = theme::palette();
    let Some(state) = &view.state else { return div() };
    let line = div()
        .mt(px(2.0))
        .flex()
        .flex_wrap()
        .items_center()
        .text_size(px(13.0))
        .text_color(p.text_tertiary)
        .child(format!(
            "{} · {} · ",
            said::kind_label(state.kind),
            t!("watchTogether:affinityDeckCount", count = state.deck_size as i64)
        ))
        .child(
            div()
                .id("affinity-change")
                .cursor_pointer()
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.accent)
                .hover(|style| style.underline())
                .child(t!("watchTogether:affinityChange"))
                .on_click(cx.listener(|affinity, _, _, cx| {
                    affinity.ask(
                        WtAffinityIntent::Show {
                            view: WtAffinityModalView::Kinds,
                        },
                        cx,
                    )
                })),
        );
    let quit = Button::new("affinity-quit", t!("watchTogether:affinityQuit"))
        .variant(ButtonVariant::Soft)
        .size(ButtonSize::Small)
        .icon(Icon::SignOut)
        .title(t!("watchTogether:affinityQuitLabel"))
        .on_click(cx.listener(|affinity, _, _, cx| affinity.ask(WtAffinityIntent::Quit, cx)));
    let members = view.members.iter().map(|member| {
        let joined = member.judged.is_some();
        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .py(px(4.0))
            .pl(px(4.0))
            .pr(px(12.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.surface_2)
            .when(!joined, |chip| chip.opacity(0.6))
            .child(rows::avatar(&member.face, "", 20.0))
            .child(
                div()
                    .text_size(px(12.0))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(p.text_primary)
                    .child(if member.is_self {
                        t!("watchTogether:affinityYou")
                    } else {
                        member.name.clone()
                    }),
            )
            .child(
                div()
                    .text_size(px(12.0))
                    .text_color(p.text_tertiary)
                    .child(match member.judged {
                        Some(count) => t!("watchTogether:affinityJudged", count = count as i64),
                        None => t!("watchTogether:affinityNotJoined"),
                    }),
            )
    });
    div()
        .px(px(20.0))
        .pt(px(20.0))
        .pb(px(8.0))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(12.0))
                .child(accent_round(Icon::HandHeart, 40.0, 20.0))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .child(
                            div()
                                .text_scale(theme::HEADING_3)
                                .text_color(p.text_primary)
                                .child(t!("watchTogether:affinityTitle")),
                        )
                        .child(line),
                )
                .child(quit),
        )
        .child(div().mt(px(12.0)).flex().flex_wrap().gap(px(8.0)).children(members))
}

fn control(
    id: &'static str,
    label: String,
    glyph: Icon,
    large: bool,
    ink: gpui::Rgba,
    enabled: bool,
) -> gpui::Stateful<Div> {
    let p = theme::palette();
    let side = if large { 56.0 } else { 44.0 };
    div()
        .id(id)
        .relative()
        .children(bench::probe(id))
        .w(px(76.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(6.0))
        .when(!enabled, |control| control.opacity(0.4))
        .when(enabled, |control| control.cursor_pointer())
        .child(
            div()
                // À deux verdicts, « annuler » est ENTRE les grands, centré sur leur hauteur.
                .when(!large, |round| round.my(px(6.0)))
                .size(px(side))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .border_1()
                .border_color(p.border_subtle)
                .bg(p.surface_2)
                .hover(move |style| style.bg(p.surface_3))
                .child(icon(glyph, px(if large { 26.0 } else { 20.0 }), ink)),
        )
        .child(
            div()
                .text_size(px(11.5))
                .font_weight(WEIGHT_MEDIUM)
                .text_color(p.text_tertiary)
                .child(label),
        )
}

pub fn controls(view: &WtAffinityView, window_width: f32, cx: &mut Context<Affinity>) -> Div {
    let p = theme::palette();
    let has_top = !view.deck.cards.is_empty();
    let dislike = cx.listener(move |affinity: &mut Affinity, _: &gpui::ClickEvent, _, cx| {
        affinity.judge(SwipeVerdict::Dislike, window_width, cx)
    });
    let like = cx.listener(move |affinity: &mut Affinity, _: &gpui::ClickEvent, _, cx| {
        affinity.judge(SwipeVerdict::Like, window_width, cx)
    });
    let undo = cx.listener(|affinity: &mut Affinity, _: &gpui::ClickEvent, _, cx| affinity.undo(cx));
    div()
        .flex()
        .items_start()
        .justify_center()
        .gap(px(12.0))
        .child(
            control(
                "affinity-dislike",
                t!("swipe:dislike"),
                Icon::XBold,
                true,
                theme::hex(NOPE),
                has_top,
            )
            .when(has_top, |c| c.on_click(dislike)),
        )
        .child(
            control(
                "affinity-undo",
                t!("swipe:undoShort"),
                Icon::ArrowCounterClockwiseBold,
                false,
                p.text_secondary,
                view.deck.can_undo,
            )
            .when(view.deck.can_undo, |c| c.on_click(undo)),
        )
        .child(
            control(
                "affinity-like",
                t!("swipe:like"),
                Icon::HeartFill,
                true,
                theme::hex(LIKE),
                has_top,
            )
            .when(has_top, |c| c.on_click(like)),
        )
}
