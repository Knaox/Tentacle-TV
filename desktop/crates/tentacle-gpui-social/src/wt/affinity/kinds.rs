//! LE CHOIX DU TYPE — `AffinityKindsView.tsx` : films, séries ou animés, chacun avec le nombre de
//! titres que TOUT le groupe peut lire (un type sans titre commun ne se choisit pas) ; « En cours »
//! et « Reprendre » ; en cours de séance, un changement de type (il se dit, la pile repart pour
//! tous) et le retour à la pile. Les refus se disent ici, sous la liste.
use gpui::{Context, Div, div, prelude::*, px};
use tentacle_client::{WtAffinityIntent, WtAffinityKind, WtAffinityModalView, WtAffinityView};
use tentacle_gpui_kit::components::{Button, ButtonSize};
use tentacle_gpui_kit::theme::{self, TextScaleExt, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, icon, t};

use super::chrome::accent_round;
use super::{Affinity, said};

const KINDS: [WtAffinityKind; 3] = [WtAffinityKind::Movie, WtAffinityKind::Series, WtAffinityKind::Anime];

fn glyph(kind: WtAffinityKind) -> Icon {
    match kind {
        WtAffinityKind::Movie => Icon::FilmSlate,
        WtAffinityKind::Series => Icon::Television,
        WtAffinityKind::Anime => Icon::Sparkle,
    }
}

fn round_button(id: &'static str, glyph: Icon) -> gpui::Stateful<Div> {
    let p = theme::palette();
    div()
        .id(id)
        .size(px(36.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .hover(move |style| style.bg(p.fill_soft))
        .child(icon(glyph, px(20.0), p.text_secondary))
}

fn row(view: &WtAffinityView, kind: WtAffinityKind, cx: &mut Context<Affinity>) -> gpui::Stateful<Div> {
    let p = theme::palette();
    let kinds = &view.kinds;
    let count = kinds.counts.as_ref().and_then(|counts| counts.count(kind));
    let current = view.state.as_ref().is_some_and(|state| state.kind == kind);
    let resumable = !current
        && kinds
            .counts
            .as_ref()
            .is_some_and(|counts| counts.resume.contains(&kind));
    let enabled = count.is_some_and(|count| count > 0.0) && kinds.busy.is_none();
    let detail = if kinds.busy == Some(kind) {
        t!("watchTogether:affinityPreparing")
    } else {
        match count {
            None => t!("watchTogether:affinityCounting"),
            Some(count) if count <= 0.0 => t!("watchTogether:affinityKindNone"),
            Some(count) => t!("watchTogether:affinityKindCount", count = count as i64),
        }
    };
    div()
        .id(("affinity-kind", kind as usize))
        .relative()
        .children(bench::probe(match kind {
            WtAffinityKind::Movie => "affinity.kind.movie",
            WtAffinityKind::Series => "affinity.kind.series",
            WtAffinityKind::Anime => "affinity.kind.anime",
        }))
        .w_full()
        .flex()
        .items_center()
        .gap(px(16.0))
        .px(px(16.0))
        .py(px(14.0))
        .rounded(theme::RADIUS_LG)
        .bg(p.surface_2)
        .when(enabled, |row| {
            row.cursor_pointer()
                .hover(move |style| style.bg(p.surface_3))
                .on_click(cx.listener(move |affinity, _, _, cx| affinity.ask(WtAffinityIntent::Start { kind }, cx)))
        })
        .when(!enabled, |row| row.opacity(0.5))
        .child(accent_round(glyph(kind), 44.0, 20.0))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .text_size(px(15.0))
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(said::kind_label(kind)),
                )
                .child(div().text_size(px(12.0)).text_color(p.text_tertiary).child(detail)),
        )
        .when(current || resumable, |row| {
            row.child(
                div()
                    .px(px(10.0))
                    .py(px(2.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(p.fill_soft)
                    .text_size(px(12.0))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(p.text_secondary)
                    .child(if current {
                        t!("watchTogether:affinityCurrent")
                    } else {
                        t!("watchTogether:affinityResume")
                    }),
            )
        })
        .child(icon(Icon::CaretRight, px(16.0), p.text_quaternary))
}

pub fn render(view: &WtAffinityView, cx: &mut Context<Affinity>) -> Div {
    let p = theme::palette();
    let switching = view.state.is_some();
    let lead = if switching {
        round_button("affinity-back", Icon::ArrowLeft)
            .ml(px(-8.0))
            .on_click(cx.listener(|affinity, _, _, cx| {
                affinity.ask(
                    WtAffinityIntent::Show {
                        view: WtAffinityModalView::Deck,
                    },
                    cx,
                )
            }))
            .into_any_element()
    } else {
        accent_round(Icon::HandHeart, 44.0, 20.0).into_any_element()
    };
    // En cours de séance, on revient à la pile (Échap quitte) ; sans séance, fermer ne quitte rien.
    let close = (!switching).then(|| {
        round_button("affinity-close", Icon::X)
            .mr(px(-8.0))
            .mt(px(-4.0))
            .on_click(cx.listener(|affinity, _, _, cx| affinity.ask(WtAffinityIntent::Quit, cx)))
    });
    let header = div()
        .flex()
        .items_start()
        .gap(px(12.0))
        .px(px(24.0))
        .pt(px(24.0))
        .pb(px(16.0))
        .child(lead)
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .text_scale(theme::HEADING_3)
                        .text_color(p.text_primary)
                        .child(if switching {
                            t!("watchTogether:affinityChooseKind")
                        } else {
                            t!("watchTogether:affinityFind")
                        }),
                )
                .child(
                    div()
                        .mt(px(2.0))
                        .text_size(px(13.0))
                        .line_height(px(20.0))
                        .text_color(p.text_tertiary)
                        .child(if switching {
                            t!("watchTogether:affinitySwitchWarning")
                        } else {
                            t!("watchTogether:affinityFindHint")
                        }),
                ),
        )
        .children(close);
    let list = if view.kinds.failed {
        div()
            .px(px(16.0))
            .py(px(16.0))
            .rounded(theme::RADIUS_LG)
            .bg(p.surface_2)
            .flex()
            .flex_col()
            .items_center()
            .child(
                div()
                    .text_size(px(14.0))
                    .text_color(p.text_secondary)
                    .child(t!("watchTogether:affinityKindsError")),
            )
            .child(
                div().mt(px(12.0)).child(
                    Button::new("affinity-kinds-retry", t!("watchTogether:affinityRetry"))
                        .size(ButtonSize::Small)
                        .on_click(cx.listener(|affinity, _, _, cx| affinity.ask(WtAffinityIntent::Retry, cx))),
                ),
            )
    } else {
        div()
            .flex()
            .flex_col()
            .gap(px(8.0))
            .children(KINDS.map(|kind| row(view, kind, cx)))
    };
    let small = |said: String| {
        div()
            .text_size(px(12.0))
            .line_height(px(19.0))
            .text_color(p.text_tertiary)
            .child(said)
    };
    div().flex().flex_col().min_h_0().child(header).child(
        div()
            .px(px(24.0))
            .pb(px(24.0))
            .child(list)
            .children(view.kinds.problem.as_ref().map(|problem| {
                div()
                    .mt(px(12.0))
                    .text_size(px(12.0))
                    .text_color(p.status_error_fg)
                    .child(said::text(problem))
            }))
            .child(small(t!("watchTogether:affinityScope")).mt(px(16.0)))
            .child(small(t!("watchTogether:affinityPrivate")).mt(px(4.0))),
    )
}
