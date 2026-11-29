//! Le PANNEAU des notifications (`NotificationPanel.tsx` dans le `FloatingLayer` de la cloche) :
//! 384 de large, `rounded-tile`, `--surface-dropdown`, `shadow-menu` ; un en-tête qui ne défile
//! pas (titre, non lues, « Tout marquer comme lu », sélection, tout supprimer), puis les lignes par
//! jour — « Aujourd'hui », « Plus tôt » — ou l'état vide.
use gpui::{
    Anchor, AnyElement, Context, Div, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, point, prelude::FluentBuilder, px,
};
use tentacle_client::{NotificationCenter, NotificationPeriod};
use tentacle_gpui_kit::components::{self, ButtonVariant, skeleton};
use tentacle_gpui_kit::engine::Loadable;
use tentacle_gpui_kit::glass::{self, GlassSpec};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, icon, t};

use super::parts::{empty, tool};
use super::{Bell, row};

/// `w-[24rem]`.
const WIDTH: f32 = 384.0;
/// L'écart sous le bouton (`FloatingLayer`, `gap` par défaut).
const GAP: f32 = 8.0;
/// Le bord droit du panneau dépasse celui du bouton de 7,75 points (relevé de la référence).
const OVERHANG: f32 = 7.75;

pub fn render(bell: &mut Bell, window: &mut Window, cx: &mut Context<Bell>) -> AnyElement {
    let Some(anchor) = bell.anchor else {
        return div().into_any_element();
    };
    let p = theme::palette();
    let top = anchor.bottom() + px(GAP);
    // Le calque borne le panneau à la fenêtre : seule la liste défile.
    let max_height = (window.viewport_size().height - top - px(GAP)).max(px(160.0));
    // Une surface de VERRE du kit (CEF : `lg-menu lg-menu-wide`, rayon du verre 22 — `--lg-radius-lg`).
    let content = glass::surface("notif.panel", GlassSpec::surface().radius(22.0))
        .w(px(WIDTH))
        .max_h(max_height)
        .flex()
        .flex_col()
        .overflow_hidden()
        .rounded(theme::RADIUS_XL)
        .bg(p.surface_dropdown)
        .shadow(theme::shadow_dropdown())
        .children(bench::probe("notif.panel"))
        .child(header(bell, cx))
        .child(body(bell, cx));
    components::floating(
        "notif-panel",
        Anchor::TopRight,
        point(anchor.right() + px(OVERHANG), top),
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
    let titles = div()
        .min_w_0()
        .flex_1()
        .child(
            div()
                .font_family(theme::FONT_DISPLAY)
                .text_size(px(14.0))
                .line_height(px(20.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary)
                .child(title),
        )
        .when(!bell.selecting && unread > 0, |titles| {
            titles.child(
                div()
                    .text_size(px(12.0))
                    .line_height(px(16.0))
                    .text_color(p.text_tertiary)
                    .child(t!("notifications:unreadCount", count = unread)),
            )
        });
    let row = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.0))
        .px(px(16.0))
        .py(px(12.0))
        .border_b_1()
        .border_color(p.border_subtle)
        .child(titles);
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

/// « Tout marquer comme lu » : `btn btn-sm btn-ghost text-accent`, l'icône des deux coches.
fn mark_all(cx: &mut Context<Bell>) -> impl IntoElement {
    let p = theme::palette();
    div()
        .id("notif-mark-all")
        .h(px(32.0))
        .px(px(13.0))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(6.0))
        .rounded(theme::RADIUS_PILL)
        .text_size(px(13.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(p.accent)
        .cursor_pointer()
        .hover(|style| style.bg(theme::palette().cta_ghost_bg_hover))
        .child(icon(Icon::Checks, px(16.0), p.accent))
        .child(t!("notifications:markAllRead"))
        .on_click(cx.listener(|bell, _, _, cx| bell.mark_all_read(cx)))
}

fn body(bell: &Bell, cx: &mut Context<Bell>) -> AnyElement {
    match bell.center.state() {
        Loadable::Loading => div()
            .p(px(16.0))
            .child(skeleton("notif-wait", px(352.0), px(56.0), theme::RADIUS_LG))
            .into_any_element(),
        Loadable::Ready(center) if !center.empty => list(bell, center, cx),
        _ => empty().into_any_element(),
    }
}

fn list(bell: &Bell, center: &NotificationCenter, cx: &mut Context<Bell>) -> AnyElement {
    let p = theme::palette();
    let mut scroll = div()
        .id("notif-list")
        .min_h_0()
        .flex_1()
        .overflow_y_scroll()
        .px(px(8.0))
        .pb(px(8.0));
    for group in &center.groups {
        let label = match group.period {
            NotificationPeriod::Today => t!("notifications:groupToday"),
            _ => t!("notifications:groupEarlier"),
        };
        scroll = scroll.child(
            div()
                .px(px(8.0))
                .pb(px(4.0))
                .pt(px(12.0))
                .bg(p.surface_dropdown)
                .text_size(px(11.0))
                .line_height(px(16.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_quaternary)
                .child(label.to_uppercase()),
        );
        let rows = group
            .rows
            .iter()
            .fold(div().flex().flex_col().gap(px(2.0)), |rows, line| {
                rows.child(row::render(bell, line, cx))
            });
        scroll = scroll.child(rows);
    }
    scroll.into_any_element()
}
