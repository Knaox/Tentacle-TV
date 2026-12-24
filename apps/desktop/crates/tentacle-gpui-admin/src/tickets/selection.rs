//! La BARRE DE SÉLECTION des tickets (`SelectionToolbar` dans `SelectionBarFrame`) : une capsule
//! opaque qui flotte en bas de la fenêtre (peau de l'avis, `.ui-toast`), le compte à gauche, puis
//! « Tout sélectionner », « Annuler » et « Supprimer (N) » — le seul en couleur —, confirmé par le
//! dialogue (`deleteConfirmTitle`). Un calque de racine : aucun conteneur défilant ne la rogne.
use gpui::{AnyElement, App, Global, IntoElement, ParentElement, Styled, WeakEntity, Window, div, px};
use tentacle_client::CommunityIntent;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, ConfirmSpec, confirm_dialog, modal, toast};
use tentacle_gpui_kit::{engine, layers, motion, t, theme};

use super::{TicketsBoard, live};
use tentacle_gpui_kit::components::Floats as _;

/// Le tableau en sélection (le seul : une page à la fois).
#[derive(Default)]
struct Selecting(Option<WeakEntity<TicketsBoard>>);

impl Global for Selecting {}

/// Pose le calque (une fois, par `init`).
pub fn init(cx: &mut App) {
    cx.set_global(Selecting::default());
    layers::register(cx, layers::OVERLAY, render);
}

/// Le tableau entre en sélection (`None` : il en sort).
pub fn set(board: Option<WeakEntity<TicketsBoard>>, cx: &mut App) {
    if cx.has_global::<Selecting>() {
        cx.global_mut::<Selecting>().0 = board;
    }
}

fn render(_: &mut Window, cx: &mut App) -> Option<AnyElement> {
    let weak = cx.try_global::<Selecting>()?.0.clone()?;
    let board = weak.upgrade()?;
    let (selecting, count, all_ids, deleting) = {
        let board = board.read(cx);
        (board.selecting, board.selected.len(), board.all_ids(), board.deleting)
    };
    if !selecting {
        return None;
    }
    let p = theme::palette();
    let (all_weak, cancel_weak, delete_weak) = (weak.clone(), weak.clone(), weak);
    let actions = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(6.0))
        .child(
            Button::new("tickets-select-all", t!("common:selectAll"))
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .on_click(move |_, _, cx| {
                    let ids = all_ids.clone();
                    let _ = all_weak.update(cx, |board, cx| {
                        board.selected = ids.into_iter().collect();
                        cx.notify();
                    });
                }),
        )
        .child(
            Button::new("tickets-select-cancel", t!("common:cancel"))
                .variant(ButtonVariant::Soft)
                .size(ButtonSize::Small)
                .on_click(move |_, _, cx| {
                    let _ = cancel_weak.update(cx, |board, cx| board.leave_selection(cx));
                }),
        )
        .child(
            Button::new(
                "tickets-select-delete",
                if deleting {
                    t!("common:loading")
                } else {
                    t!("common:deleteCount", count = count)
                },
            )
            .variant(ButtonVariant::Danger)
            .size(ButtonSize::Small)
            .disabled(count == 0 || deleting)
            .on_click(move |_, _, cx| confirm_delete(delete_weak.clone(), count, cx)),
        );
    // La barre flotte sur la liste : elle arrête le clic et le survol (H-29).
    let bar = div()
        .floats()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x(px(20.0))
        .gap_y(px(8.0))
        .py(px(8.0))
        .pl(px(20.0))
        .pr(px(8.0))
        .rounded(theme::RADIUS_2XL)
        .bg(p.surface_3)
        .shadow(theme::shadow_dropdown())
        .child(
            div()
                .text_size(px(14.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .child(t!("common:selectedCount", count = count)),
        )
        .child(actions);
    Some(
        div()
            .size_full()
            .flex()
            .flex_col()
            .items_center()
            .justify_end()
            .px(px(16.0))
            .pb(px(24.0))
            .child(motion::rise_in(
                "tickets-selection-bar",
                bar,
                theme::DURATION_MENU_IN,
                12.0,
            ))
            .into_any_element(),
    )
}

/// « Supprimer (N) » : le dialogue, puis la suppression (`useDeleteTickets`), la sélection quittée.
fn confirm_delete(board: WeakEntity<TicketsBoard>, count: usize, cx: &mut App) {
    let spec = ConfirmSpec {
        title: t!("tickets:deleteConfirmTitle", count = count).into(),
        message: t!("tickets:deleteConfirmBody").into(),
        confirm: t!("tickets:deleteTicket", count = count).into(),
        cancel: t!("common:cancel").into(),
        danger: true,
    };
    confirm_dialog(cx, spec, move |dialog, _, cx| {
        let Ok(ids) = board.update(cx, |board, cx| {
            board.deleting = true;
            cx.notify();
            board.selected.iter().cloned().collect::<Vec<_>>()
        }) else {
            return;
        };
        let _ = dialog.update(cx, |dialog, cx| dialog.set_pending(true, cx));
        let (client, board) = (engine::client(cx), board.clone());
        cx.spawn(async move |cx| {
            let ok = client.ask(CommunityIntent::TicketsDelete { ids }).await.is_ok();
            cx.update(|cx| {
                modal::close(cx);
                if !ok {
                    toast::failed(cx, t!("tickets:deleteFailed"));
                }
                let _ = board.update(cx, |board, cx| {
                    board.deleting = false;
                    if ok {
                        board.leave_selection(cx);
                    }
                    cx.notify();
                });
                live::changed(cx);
            });
        })
        .detach();
    });
}
