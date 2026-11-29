//! L'ENTRÉE de l'affinité, là où l'on voit la salle (`AffinityEntry.tsx`) : le panneau de la barre
//! et la modale du groupe. Seul dans la salle, elle reste visible mais inactive, et dit pourquoi.
//! Absente sans affinité (pas de salle, ou en direct : SyncPlay n'en a pas).
use gpui::{
    AnyElement, App, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div, px,
};
use tentacle_client::WtAffinityView;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, eyebrow};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, icon, t};

use super::chrome::accent_round;
use super::{handle, said};

fn affinity_view(cx: &App) -> Option<WtAffinityView> {
    handle(cx)?.read(cx).view().cloned().filter(|view| view.available)
}

fn detail(view: &WtAffinityView) -> String {
    if view.alone {
        t!("watchTogether:affinityNeedTwo")
    } else if let Some(state) = &view.state {
        format!(
            "{} · {}",
            said::kind_label(state.kind),
            t!("watchTogether:affinityInProgress")
        )
    } else {
        t!("watchTogether:affinityFindHint")
    }
}

/// La ligne du panneau de la barre ; `close` : ce qui doit se fermer avant (le panneau).
pub fn panel_entry(cx: &App, close: impl Fn(&mut App) + 'static) -> Option<AnyElement> {
    let view = affinity_view(cx)?;
    let p = theme::palette();
    let enabled = !view.alone;
    let mut row = div()
        .id("affinity-entry-panel")
        .relative()
        .children(bench::probe("affinity.entry"))
        .w_full()
        .flex()
        .items_center()
        .gap(px(12.0))
        .px(px(12.0))
        .py(px(10.0))
        .rounded(theme::RADIUS_LG)
        .bg(p.surface_2)
        .child(accent_round(Icon::HandHeart, 36.0, 16.0))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(t!("watchTogether:affinityFind")),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(12.0))
                        .text_color(p.text_tertiary)
                        .child(detail(&view)),
                ),
        )
        .child(icon(Icon::CaretRight, px(16.0), p.text_quaternary));
    if enabled {
        row = row
            .cursor_pointer()
            .hover(move |style| style.bg(p.surface_3))
            .on_click(move |_, _, cx| {
                close(cx);
                super::open(cx);
            });
    } else {
        row = row.opacity(0.6);
    }
    Some(row.into_any_element())
}

/// La section de la modale du groupe ; `close` : la modale de salle (elle se ferme avant).
pub fn room_entry(cx: &App, close: impl Fn(&mut App) + 'static) -> Option<AnyElement> {
    let view = affinity_view(cx)?;
    let p = theme::palette();
    let label = match &view.state {
        Some(_) if view.participant => t!("watchTogether:affinityResume"),
        Some(_) => t!("watchTogether:affinityJoin"),
        None => t!("watchTogether:affinityStart"),
    };
    Some(
        div()
            .child(eyebrow(t!("watchTogether:affinityFind")).mb(px(8.0)))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(12.0))
                    .p(px(12.0))
                    .rounded(theme::RADIUS_LG)
                    .bg(p.surface_2)
                    .child(accent_round(Icon::HandHeart, 44.0, 20.0))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .text_size(px(13.0))
                            .line_height(px(20.0))
                            .text_color(p.text_tertiary)
                            .child(detail(&view)),
                    )
                    .child(
                        Button::new("affinity-entry-room", label)
                            .variant(ButtonVariant::Accent)
                            .size(ButtonSize::Small)
                            .disabled(view.alone)
                            .on_click(move |_, _, cx| {
                                close(cx);
                                super::open(cx);
                            }),
                    ),
            )
            .into_any_element(),
    )
}
