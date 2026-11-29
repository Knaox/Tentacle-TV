//! « C'EST UN MATCH ! » — `AffinityMatchView.tsx` : la proposition faite à TOUS les participants
//! en même temps, deux réponses seulement (« Regarder ensemble », « Continuer à swiper ») ; la
//! première vaut pour tous. L'affiche entre une fois, sur un ressort qui rebondit (260 / 18, de
//! 0,8 à 1, en fondu) ; le cœur naît à 60 % après 180 ms (420 / 16). GPUI ne tourne pas une image :
//! l'affiche reste droite (la référence la penche de −8° à −3°).
use std::time::Instant;

use gpui::{Context, Div, SharedString, div, prelude::*, px, size};
use tentacle_client::{WtAffinityAnswering, WtAffinityIntent, WtAffinityMatch, WtAffinityView};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, icon, t};

use super::Affinity;
use super::motion::spring;
use crate::wt::rows;

const POSTER_W: f32 = 144.0;
const POSTER_H: f32 = 216.0;

/// L'entrée de l'affiche et du cœur, `t` secondes après l'arrivée du match.
pub fn entrance(at: Option<Instant>) -> (f32, f32, f32, f32) {
    let t = at.map_or(10.0, |at| at.elapsed().as_secs_f32());
    let poster = spring(t, 260.0, 18.0);
    let heart = spring((t - 0.18).max(0.0), 420.0, 16.0);
    (
        poster.clamp(0.0, 1.0),
        0.8 + 0.2 * poster,
        if t < 0.18 { 0.0 } else { heart.clamp(0.0, 1.0) },
        0.6 + 0.4 * heart,
    )
}

pub fn running(at: Option<Instant>) -> bool {
    at.is_some_and(|at| at.elapsed().as_secs_f32() < 1.4)
}

fn poster(proposal: &WtAffinityMatch, url: Option<String>, at: Option<Instant>) -> Div {
    let p = theme::palette();
    let (fade, scale, heart_fade, heart_scale) = entrance(at);
    let (w, h) = (POSTER_W * scale, POSTER_H * scale);
    let heart = 44.0 * heart_scale;
    div()
        .relative()
        .mx_auto()
        .w(px(POSTER_W))
        .h(px(POSTER_H))
        .child(
            div()
                .absolute()
                .left(px((POSTER_W - w) / 2.0))
                .top(px((POSTER_H - h) / 2.0))
                .w(px(w))
                .h(px(h))
                .opacity(fade)
                .rounded(theme::RADIUS_LG)
                .overflow_hidden()
                .bg(p.fill_soft)
                .shadow(theme::elev_3())
                .child(
                    ImageBox::new(SharedString::from(format!("affinity-match-{}", proposal.item_id)), url)
                        .display_size(size(px(w), px(h)))
                        .eager(),
                ),
        )
        .child(
            // Le cœur du match : la teinte franche, pleine, cerclée de la couleur de la feuille.
            div()
                .absolute()
                .right(px(-12.0 + (44.0 - heart) / 2.0))
                .bottom(px(-12.0 + (44.0 - heart) / 2.0))
                .size(px(heart + 8.0))
                .opacity(heart_fade)
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(p.surface_modal)
                .child(
                    div()
                        .size(px(heart))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(theme::RADIUS_PILL)
                        .bg(p.accent)
                        .child(icon(Icon::HeartFill, px(20.0 * heart_scale), p.on_accent)),
                ),
        )
}

pub fn render(
    view: &WtAffinityView,
    proposal: &WtAffinityMatch,
    at: Option<Instant>,
    cx: &mut Context<Affinity>,
) -> Div {
    let p = theme::palette();
    let key = if view.proposal_with_you {
        "watchTogether:affinityMatchWithYou"
    } else {
        "watchTogether:affinityMatchOthers"
    };
    let subtitle = i18n::tr_with(
        key,
        &[
            ("names", view.proposal_names.clone()),
            ("title", proposal.title.clone()),
        ],
    );
    let kind = if proposal.media_type == "tv" {
        t!("watchTogether:affinitySeries")
    } else {
        t!("watchTogether:affinityMovie")
    };
    let meta = proposal
        .year
        .map_or(kind.clone(), |year| format!("{} · {kind}", year as i64));
    let avatars = proposal.liked_by.iter().enumerate().filter_map(|(index, id)| {
        let member = view.members.iter().find(|member| &member.user_id == id)?;
        Some(
            div()
                .when(index > 0, |slot| slot.ml(px(-8.0)))
                .child(rows::avatar(&member.face, "", 30.0)),
        )
    });
    let answering = view.answering;
    let participants = view
        .state
        .as_ref()
        .map_or(1, |state| state.participants.len().saturating_sub(1).max(1));
    div()
        .px(px(24.0))
        .pb(px(24.0))
        .pt(px(36.0))
        .relative()
        .children(bench::probe("affinity.match"))
        .flex()
        .flex_col()
        .items_center()
        .text_center()
        .child(poster(proposal, view.proposal_poster.clone(), at))
        .child(
            div()
                .mt(px(32.0))
                .font_family(theme::FONT_DISPLAY)
                .text_size(px(30.0))
                .line_height(px(36.0))
                .font_weight(WEIGHT_BOLD)
                .text_color(p.text_primary)
                .child(t!("watchTogether:affinityMatchTitle")),
        )
        .child(
            div()
                .mt(px(8.0))
                .max_w(px(384.0))
                .text_size(px(15.0))
                .line_height(px(24.0))
                .text_color(p.text_primary)
                .child(subtitle),
        )
        .child(
            div()
                .mt(px(4.0))
                .text_size(px(12.0))
                .text_color(p.text_tertiary)
                .child(meta),
        )
        .child(div().mt(px(16.0)).flex().justify_center().children(avatars))
        .child(
            div()
                .mt(px(24.0))
                .w_full()
                .max_w(px(320.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    Button::new(
                        "affinity-watch",
                        if answering == Some(WtAffinityAnswering::Watch) {
                            t!("watchTogether:affinityLaunching")
                        } else {
                            t!("watchTogether:affinityWatchTogether")
                        },
                    )
                    .variant(ButtonVariant::Play)
                    .size(ButtonSize::Large)
                    .icon(Icon::PlayFill)
                    .full_width()
                    .disabled(answering.is_some())
                    .on_click(cx.listener(|affinity, _, _, cx| affinity.ask(WtAffinityIntent::Launch, cx))),
                )
                .child(
                    Button::new("affinity-keep", t!("watchTogether:affinityKeepSwiping"))
                        .variant(ButtonVariant::Soft)
                        .full_width()
                        .disabled(answering.is_some())
                        .on_click(cx.listener(|affinity, _, _, cx| affinity.ask(WtAffinityIntent::DismissMatch, cx))),
                ),
        )
        .child(
            div()
                .mt(px(12.0))
                .max_w(px(320.0))
                .text_size(px(12.0))
                .line_height(px(19.0))
                .text_color(p.text_tertiary)
                .child(t!("watchTogether:affinityFirstAnswer", count = participants as i64)),
        )
}
