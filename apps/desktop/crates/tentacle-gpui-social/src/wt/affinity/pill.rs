//! LA PILULE d'invitation (`AffinityPill.tsx`) : une affinité tourne dans la salle et je n'y
//! participe pas — « Participer ». Jamais sur une page de lecture, jamais par-dessus la modale (le
//! moteur le décide) ; au-dessus de la pilule « Lecture de groupe en cours » quand les deux se
//! montrent ; masquable pour la séance. L'habit des avis en pilule ; elle entre en montant de 20
//! (220 ms, `[0.23, 1, 0.32, 1]`).
use std::time::Duration;

use gpui::{AnyElement, App, Context, Entity, IntoElement, Render, Window, div, prelude::*, px};
use tentacle_client::WtAffinityIntent;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, IconButton, tip};
use tentacle_gpui_kit::{Icon, bench, icon, motion, t, theme};

use super::{Affinity, said};

pub struct Pill {
    affinity: Entity<Affinity>,
}

impl Pill {
    pub fn new(affinity: Entity<Affinity>, cx: &mut Context<Self>) -> Self {
        cx.observe(&affinity, |_, _, cx| cx.notify()).detach();
        Self { affinity }
    }
}

/// Le calque de la pilule : rien sans invitation à montrer.
pub fn layer(affinity: &Entity<Affinity>, pill: &Entity<Pill>, cx: &App) -> Option<AnyElement> {
    affinity.read(cx).view()?.pill.as_ref()?;
    Some(pill.clone().into_any_element())
}

impl Render for Pill {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let Some(view) = self.affinity.read(cx).view().cloned() else {
            return div();
        };
        let Some(pill) = view.pill.clone() else { return div() };
        let p = theme::palette();
        let starter = view
            .members
            .iter()
            .find(|member| member.user_id == pill.started_by)
            .map(|member| member.name.clone())
            .unwrap_or_default();
        let text = t!(
            "watchTogether:affinityPillInvite",
            name = starter,
            kind = said::kind_label(pill.kind)
        );
        let above_playback = crate::wt::group_playback_shown(cx);
        let affinity = self.affinity.clone();
        let dismiss = self.affinity.clone();
        let body = div()
            .occlude()
            .relative()
            .children(bench::probe("affinity.pill"))
            .max_w(px(640.0))
            .flex()
            .items_center()
            .gap(px(10.0))
            .pl(px(16.0))
            .pr(px(8.0))
            .py(px(8.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.surface_3)
            .shadow(theme::shadow_dropdown())
            .text_color(p.text_primary)
            .text_size(px(14.0))
            .font_weight(theme::WEIGHT_MEDIUM)
            .child(icon(Icon::HandHeartFill, px(16.0), p.accent))
            .child(div().min_w_0().truncate().child(text))
            .child(
                Button::new("affinity-pill-join", t!("watchTogether:affinityJoin"))
                    .variant(ButtonVariant::Solid)
                    .size(ButtonSize::Small)
                    .on_click(move |_, _, cx: &mut App| {
                        affinity.update(cx, |affinity, cx| {
                            affinity.ask(WtAffinityIntent::Open { view: None }, cx)
                        })
                    }),
            )
            .child(
                div()
                    .id("affinity-pill-dismiss-tip")
                    .tooltip(tip(t!("watchTogether:affinityDismiss")))
                    .child(
                        IconButton::new("affinity-pill-dismiss", Icon::X)
                            .size(ButtonSize::Small)
                            .on_click(move |_, _, cx: &mut App| {
                                dismiss.update(cx, |affinity, cx| affinity.ask(WtAffinityIntent::PillDismiss, cx))
                            }),
                    ),
            );
        let body = motion::rise_in(
            ("affinity-pill", pill.session_id as u64),
            body,
            Duration::from_millis(220),
            20.0,
        );
        div()
            .absolute()
            .bottom(px(if above_playback { 80.0 } else { 20.0 }))
            .left_0()
            .right_0()
            .px(px(16.0))
            .flex()
            .justify_center()
            .child(body)
    }
}
