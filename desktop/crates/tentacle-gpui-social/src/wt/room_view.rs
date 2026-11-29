//! La SALLE (`RoomView.tsx`) : ce qu'elle a au programme, qui est là, qui est invité — et le geste
//! suivant, inviter (l'hôte) ou fermer. Sans rien au programme, elle le dit et dit comment faire.
use gpui::{
    App, Context, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::{WatchTogetherIntent, WtAvatarFace, WtPendingInvite as PendingInvite};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, eyebrow, modal, tip};
use tentacle_gpui_kit::theme::{self, TextScaleExt};
use tentacle_gpui_kit::{Icon, bench, icon, route, t};

use super::room::{RoomModal, View};
use super::rows;

pub fn render(modal: &RoomModal, fresh: bool, cx: &mut Context<RoomModal>) -> Div {
    let p = theme::palette();
    let Some(view) = modal.seat.read(cx).view.clone() else {
        return div();
    };
    let Some(room) = view.room.clone() else { return div() };
    let header = div()
        .flex()
        .items_start()
        .gap(px(12.0))
        .px(px(24.0))
        .pb(px(16.0))
        .pt(px(24.0))
        .child(
            div()
                .size(px(44.0))
                .flex_none()
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(p.accent_soft)
                .child(icon(Icon::UsersFill, px(20.0), p.accent)),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .text_scale(theme::HEADING_3)
                        .font_family(theme::FONT_DISPLAY)
                        .text_color(p.text_primary)
                        .child(if fresh {
                            t!("watchTogether:roomReady")
                        } else {
                            t!("watchTogether:yourRoom")
                        }),
                )
                .child(
                    div()
                        .mt(px(2.0))
                        .text_size(px(13.0))
                        .line_height(px(21.0))
                        .text_color(p.text_tertiary)
                        .child(t!("watchTogether:roomHint")),
                ),
        )
        .child(close_button());
    let program = match &room.item_id {
        Some(item_id) => program_card(modal, item_id.clone()),
        None => div()
            .rounded(theme::RADIUS_XL)
            .bg(p.surface_2)
            .px(px(16.0))
            .py(px(12.0))
            .text_size(px(13.0))
            .line_height(px(21.0))
            .text_color(p.text_tertiary)
            .child(t!("watchTogether:roomNoItem")),
    };
    let mut members = div().mx(px(-8.0)).flex().flex_col();
    for (row, face) in view.member_rows.iter().zip(view.member_faces.iter()) {
        members = members.child(rows::room_member(row, face, cx));
    }
    for (index, invite) in view.pending_invites.iter().enumerate() {
        let face = view
            .pending_faces
            .get(index)
            .cloned()
            .unwrap_or_else(|| WtAvatarFace::of(&invite.username));
        members = members.child(pending_row(invite, face));
    }
    let alone = view.may_invite && room.members.len() == 1 && view.pending_invites.is_empty();
    let body = div()
        .id("wt-room-body")
        .min_h_0()
        .flex_1()
        .overflow_y_scroll()
        .px(px(24.0))
        .pb(px(20.0))
        .flex()
        .flex_col()
        .gap(px(20.0))
        .child(
            div()
                .child(eyebrow(t!("watchTogether:onTheProgram")).mb(px(8.0)))
                .child(program),
        )
        .child(
            div()
                .child(eyebrow(t!("watchTogether:inTheRoom", count = room.members.len())).mb(px(4.0)))
                .child(members)
                .when(alone, |section| {
                    section.child(
                        div()
                            .mt(px(8.0))
                            .text_size(px(13.0))
                            .text_color(p.text_tertiary)
                            .child(t!("watchTogether:roomAlone")),
                    )
                }),
        )
        .children(super::affinity::room_entry(cx, modal::close));
    let invite = view.may_invite;
    let footer = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .border_t_1()
        .border_color(p.border_subtle)
        .px(px(24.0))
        .py(px(16.0))
        .child(
            div().ml(px(-8.0)).child(
                Button::new("wt-room-leave", t!("watchTogether:leaveGroup"))
                    .variant(ButtonVariant::Ghost)
                    .icon(Icon::SignOut)
                    .disabled(modal.leaving)
                    .on_click(cx.listener(|modal, _, _, cx| {
                        modal.leaving = true;
                        modal
                            .seat
                            .update(cx, |seat, cx| seat.ask(WatchTogetherIntent::SessionLeave, cx));
                        cx.notify();
                    })),
            ),
        )
        .child(if invite {
            Button::new("wt-room-invite", t!("watchTogether:inviteMembers"))
                .variant(ButtonVariant::Solid)
                .icon(Icon::UserPlus)
                .on_click(cx.listener(|modal, _, window, cx| modal.show(View::Invite, window, cx)))
        } else {
            Button::new("wt-room-close", t!("watchTogether:close"))
                .variant(ButtonVariant::Solid)
                .on_click(|_, _, cx: &mut App| modal::close(cx))
        });
    div()
        .flex()
        .flex_col()
        .min_h_0()
        .child(header)
        .child(body)
        .child(footer)
}

/// Le rond de fermeture (`icon-btn -mr-2 -mt-1 h-9 w-9`).
fn close_button() -> impl gpui::IntoElement {
    let p = theme::palette();
    div()
        .id("wt-room-close-x")
        .mr(px(-8.0))
        .mt(px(-4.0))
        .size(px(36.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .hover(|style| style.bg(theme::palette().fill_subtle))
        .tooltip(tip(t!("watchTogether:close")))
        .relative()
        .children(bench::probe("wt-room-close-x"))
        .child(icon(Icon::X, px(20.0), p.text_secondary))
        .on_click(|_, _, cx: &mut App| modal::close(cx))
}

/// Le titre au programme : son nom, sa ligne (série · épisode, ou l'année), « Lancer ».
fn program_card(modal: &RoomModal, item_id: String) -> Div {
    let p = theme::palette();
    let item = modal.program.get();
    let title = item.map_or_else(
        || "…".to_owned(),
        |item| item.series_name.clone().unwrap_or_else(|| item.name.clone()),
    );
    let subtitle = item.and_then(|item| match &item.series_name {
        Some(_) => Some(item.name.clone()),
        None => item.production_year.map(|year| year.to_string()),
    });
    div()
        .flex()
        .items_center()
        .gap(px(12.0))
        .rounded(theme::RADIUS_XL)
        .bg(p.surface_2)
        .p(px(10.0))
        .child(
            div()
                .w(px(44.0))
                .h(px(66.0))
                .flex_none()
                .rounded(theme::RADIUS_SM)
                .bg(p.fill_soft),
        )
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .truncate()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(title),
                )
                .children(subtitle.map(|line| {
                    div()
                        .truncate()
                        .text_size(px(12.0))
                        .text_color(p.text_tertiary)
                        .child(line)
                })),
        )
        .child(
            Button::new("wt-room-start", t!("watchTogether:startPlayback"))
                .variant(ButtonVariant::Play)
                .size(ButtonSize::Small)
                .icon(Icon::PlayFill)
                .on_click(move |_, _, cx: &mut App| {
                    modal::close(cx);
                    route::navigate(format!("/watch/{item_id}").as_str(), cx);
                }),
        )
}

/// Une personne invitée sans réponse : même gabarit, en retrait, un sablier IMMOBILE.
fn pending_row(invite: &PendingInvite, face: WtAvatarFace) -> Div {
    let p = theme::palette();
    div()
        .min_h(px(56.0))
        .flex()
        .items_center()
        .gap(px(12.0))
        .rounded(theme::RADIUS_MD)
        .px(px(8.0))
        .py(px(8.0))
        .child(rows::avatar(&face, "none", 36.0).opacity(0.6))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .child(
                    div()
                        .truncate()
                        .text_size(px(14.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(p.text_secondary)
                        .child(invite.username.clone()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.0))
                        .text_size(px(12.0))
                        .text_color(p.text_tertiary)
                        .child(icon(Icon::Hourglass, px(12.0), p.text_tertiary))
                        .child(t!("watchTogether:invitePending")),
                ),
        )
}
