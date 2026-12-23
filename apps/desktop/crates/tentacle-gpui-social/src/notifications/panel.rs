//! LE PANNEAU (`.pop`) : à droite de la colonne, son bas à celui de la fenêtre ; un en-tête qui ne défile pas
//! (le titre, « Tout marquer lu », la sélection, tout supprimer), puis les lignes par jour. Vide, il le dit ;
//! sans réponse du serveur, il le dit aussi, et propose de réessayer.
use gpui::{
    Anchor, AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, Window, div, point, prelude::FluentBuilder, px,
};
use tentacle_client::{NotificationCenter, NotificationPeriod};
use tentacle_gpui_kit::components::{self, ButtonVariant, TitleSize, cap, skeleton};
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::glass::{self, GlassSpec};
use tentacle_gpui_kit::paint::frost::Grade;
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, page, t};

use super::parts::{empty, failed, tool};
use super::{Bell, row};

const WIDTH: f32 = 380.0;
/// L'écart entre la colonne et le panneau, et sous lui.
const GAP: f32 = 10.0;
const BELOW: f32 = 12.0;

pub fn render(bell: &mut Bell, window: &mut Window, cx: &mut Context<Bell>) -> AnyElement {
    let tall = window.viewport_size().height;
    let bottom = tall - px(BELOW);
    // Le panneau tient dans la fenêtre (84 % au plus) : seule la liste défile.
    let max_height = (tall * 0.84).min(bottom - px(GAP));
    let content = glass::surface("notif.panel", GlassSpec::surface().radius(24.0))
        .w(px(WIDTH))
        .max_h(max_height)
        .flex()
        .flex_col()
        .overflow_hidden()
        .plate(px(24.0), Grade::Deep)
        .shadow(theme::shadow_dropdown())
        .children(bench::probe("notif.panel"))
        .child(header(bell, cx))
        .child(body(bell, cx));
    components::floating(
        "notif-panel",
        Anchor::BottomLeft,
        point(page::place().left + px(GAP), bottom),
        content,
        cx.listener(|bell, _, _, cx| {
            // La confirmation « Tout supprimer » est posée par-dessus : un clic dedans ne ferme rien.
            if !components::modal::is_open(cx) {
                bell.close(cx);
            }
        }),
    )
    .into_any_element()
}

fn header(bell: &Bell, cx: &mut Context<Bell>) -> Div {
    let p = theme::palette();
    let unread = bell.unread();
    let empty = bell.center.get().is_none_or(|center| center.empty);
    let title = if bell.selecting {
        t!("notifications:selected", count = bell.selected.len())
    } else {
        t!("notifications:title")
    };
    let row = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.0))
        .pl(px(24.0))
        .pr(px(16.0))
        .pt(px(18.0))
        .pb(px(8.0))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(components::title(title, TitleSize::D3).max_width(px(190.0))),
        );
    if bell.selecting {
        let ids: Vec<String> = bell
            .center
            .get()
            .map(|center| {
                center
                    .groups
                    .iter()
                    .flat_map(|group| group.rows.iter().map(|row| row.id.clone()))
                    .collect()
            })
            .unwrap_or_default();
        let none = bell.selected.is_empty();
        return row
            .child(
                tool(
                    "notif-select-all",
                    Icon::ListChecks,
                    p.text_tertiary,
                    p.fill_soft,
                    p.text_primary,
                )
                .tooltip(components::tip(t!("notifications:select")))
                .on_click(cx.listener(move |bell, _, _, cx| {
                    bell.selected = ids.iter().cloned().collect();
                    cx.notify();
                })),
            )
            .child(
                tool(
                    "notif-delete-selected",
                    Icon::Trash,
                    p.status_error_fg,
                    p.danger_surface,
                    p.status_error_fg,
                )
                .when(none, |button| button.opacity(0.4))
                .tooltip(components::tip(t!("notifications:deleteSelected")))
                .on_click(cx.listener(move |bell, _, _, cx| {
                    if !bell.selected.is_empty() {
                        bell.delete_selected(cx);
                    }
                })),
            )
            .child(
                components::Button::new("notif-cancel", t!("notifications:cancel"))
                    .variant(ButtonVariant::Ghost)
                    .size(components::ButtonSize::Small)
                    .on_click(cx.listener(|bell, _, _, cx| {
                        bell.selecting = false;
                        bell.selected.clear();
                        cx.notify();
                    })),
            );
    }
    row.when(unread > 0, |row| row.child(mark_all(cx))).when(!empty, |row| {
        row.child(
            tool(
                "notif-select",
                Icon::ListChecks,
                p.text_tertiary,
                p.fill_soft,
                p.text_primary,
            )
            .tooltip(components::tip(t!("notifications:select")))
            .on_click(cx.listener(|bell, _, _, cx| {
                bell.selecting = true;
                cx.notify();
            })),
        )
        .child(
            tool(
                "notif-delete-all",
                Icon::Trash,
                p.text_tertiary,
                p.danger_surface,
                p.status_error_fg,
            )
            .tooltip(components::tip(t!("notifications:deleteAll")))
            .on_click(cx.listener(|bell, _, _, cx| super::confirm::open(bell, cx))),
        )
    })
}

/// « Tout marquer lu » : un mot, sans fond.
fn mark_all(cx: &mut Context<Bell>) -> impl IntoElement {
    div()
        .id("notif-mark-all")
        .children(bench::probe("notif-mark-all"))
        .px(px(8.0))
        .py(px(5.0))
        .flex_none()
        .rounded(theme::RADIUS_PILL)
        .text_size(px(14.5))
        .line_height(px(20.0))
        .text_color(theme::palette().text_tertiary)
        .cursor_pointer()
        .hover(|style| style.text_color(theme::palette().text_primary))
        .child(t!("notifications:markAllRead"))
        .on_click(cx.listener(|bell, _, _, cx| bell.mark_all_read(cx)))
}

fn body(bell: &Bell, cx: &mut Context<Bell>) -> AnyElement {
    match bell.center.state() {
        Loadable::Ready(center) if center.empty => empty().into_any_element(),
        Loadable::Failed(_) if bell.center.get().is_none() => div()
            .child(failed())
            .child(
                div().pb(px(28.0)).flex().justify_center().child(
                    components::Button::new("notif-retry", t!("common:retry"))
                        .on_click(cx.listener(|bell, _, _, cx| bell.reload(cx))),
                ),
            )
            .into_any_element(),
        _ => match bell.center.get() {
            Some(center) => list(bell, center, cx),
            None => div()
                .px(px(24.0))
                .pt(px(8.0))
                .pb(px(24.0))
                .flex()
                .flex_col()
                .gap(px(20.0))
                .children((0..3usize).map(|rank| skeleton(("notif-wait", rank), px(332.0), px(69.0), px(10.0))))
                .into_any_element(),
        },
    }
}

fn list(bell: &Bell, center: &NotificationCenter, cx: &mut Context<Bell>) -> AnyElement {
    let mut scroll = div()
        .id("notif-list")
        .min_h_0()
        .flex_1()
        .overflow_y_scroll()
        .px(px(16.0))
        .pb(px(16.0));
    for group in &center.groups {
        let label = match group.period {
            NotificationPeriod::Today => t!("notifications:groupToday"),
            _ => t!("notifications:groupEarlier"),
        };
        // Un seul jour : son nom n'apprend rien.
        if center.groups.len() > 1 {
            scroll = scroll.child(cap(label).px(px(8.0)).pt(px(10.0)).pb(px(2.0)));
        }
        for line in &group.rows {
            scroll = scroll.child(row::render(bell, line, cx));
        }
    }
    scroll.into_any_element()
}
