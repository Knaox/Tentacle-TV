//! Une salle Watch Together et les connectés sans lecture, en lignes de la maquette : les visages, qui, où
//! chacun en est, la main pour intervenir.
use gpui::{Context, Div, InteractiveElement, IntoElement, ParentElement, Styled, div, prelude::FluentBuilder, px};
use tentacle_client::{
    AdminCommandKind, AdminGroupCard, AdminIdleSession, admin_button_status, admin_live_position_ticks,
};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::{Icon, bench, t, theme};

use super::SessionsPage;
use super::card::{progress, titled};
use super::details::{app_label, delivery_chip, guest_tag};
use super::pills::{Reach, command_status, icon_action};
use crate::kit::face;
use crate::pan;

/// Les visages montrés avant de s'en tenir au nombre.
const FACES: usize = 5;

pub fn group_row(group: &AdminGroupCard, page: &SessionsPage, cx: &mut Context<SessionsPage>) -> Div {
    let feedback = page.feedback_of(&group.group_id);
    let position = admin_live_position_ticks(
        group.position_ticks,
        group.position_at,
        group.is_paused,
        page.now,
        page.clock_offset(),
        group.run_time_ticks,
    );
    let host = group
        .members
        .iter()
        .find(|member| member.is_host)
        .or(group.members.first())
        .map_or_else(|| "—".to_owned(), |member| member.user_name.clone());
    let film = group
        .title
        .as_ref()
        .map_or_else(|| "—".to_owned(), |title| title.title.clone());
    let faces = pan::stacked_faces(
        group
            .members
            .iter()
            .take(FACES)
            .map(|member| face(&member.user_name, 34.0)),
    );
    let p = theme::palette();
    let body = div()
        .child(pan::name(t!("mueAdmin:sessions.roomOf", name = host)).truncate())
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap_x(px(12.0))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .text_color(p.text_tertiary)
                .child(div().min_w_0().truncate().child(titled(
                    &film,
                    group.title.as_ref().and_then(|title| title.episode.as_deref()),
                )))
                .child(t!("sessions:groupOf", count = group.members.len()))
                .child(command_status(group.is_paused, feedback)),
        );
    let ribbon = group.title.is_some().then(|| {
        progress(
            group.artwork.as_deref(),
            &group.group_id,
            position,
            group.run_time_ticks,
        )
        .mb(px(12.0))
    });
    div()
        .relative()
        .children(bench::probe("admin.group"))
        .child(pan::line_with(
            Some(faces.into_any_element()),
            body,
            Some(group_actions(group, page, cx).into_any_element()),
        ))
        .children(ribbon)
        .child(members(group))
}

/// Où en est chacun : à l'heure, en retard de tant, en attente.
fn members(group: &AdminGroupCard) -> Div {
    let rows = group.members.iter().map(|member| {
        let status = match member.status.as_str() {
            "drift" => t!("sessions:drift", ms = member.drift_ms.unwrap_or(0)),
            other => t!(&format!("sessions:{other}")),
        };
        div()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(10.0))
            .child(face(&member.user_name, 28.0))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .text_size(px(13.0))
                    .line_height(px(18.0))
                    .child(
                        div()
                            .truncate()
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .text_color(theme::palette().text_primary)
                            .child(member.user_name.clone()),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_color(theme::palette().text_tertiary)
                            .child(status),
                    ),
            )
            .children(member.delivery.as_deref().map(|kind| delivery_chip(kind, None)))
    });
    pan::columns(2)
        .gap_x(px(28.0))
        .gap_y(px(10.0))
        .pb(px(14.0))
        .children(rows)
}

/// « Message au groupe » et « Arrêter pour tous ».
fn group_actions(group: &AdminGroupCard, page: &SessionsPage, cx: &mut Context<SessionsPage>) -> Div {
    let feedback = page.feedback_of(&group.group_id);
    let status = |commands: &[AdminCommandKind]| admin_button_status(feedback, commands);
    let (message_id, stop_id) = (group.group_id.clone(), group.group_id.clone());
    pan::aside()
        .child(icon_action(
            format!("group-message-{}", group.group_id),
            Icon::ChatText,
            t!("sessions:messageGroup"),
            Reach::Plain,
            status(&[AdminCommandKind::Message]),
            cx.listener(move |page, _, _, cx| page.compose_to_group(message_id.clone(), cx)),
        ))
        .child(
            Button::new(
                gpui::ElementId::Name(format!("group-stop-{}", group.group_id).into()),
                t!("sessions:stopAll"),
            )
            .size(ButtonSize::Small)
            .variant(ButtonVariant::Danger)
            .on_click(cx.listener(move |page, _, _, cx| page.confirm_group_stop(stop_id.clone(), cx))),
        )
}

/// Un connecté sans lecture.
pub fn idle_row(session: &AdminIdleSession, page: &SessionsPage, cx: &mut Context<SessionsPage>) -> Div {
    let status = admin_button_status(page.feedback_of(&session.id), &[AdminCommandKind::Message]);
    let id = session.id.clone();
    let body = div()
        .min_w_0()
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(pan::name(session.user_name.clone()).truncate())
                .children(guest_tag(session.family_guest_of.as_ref())),
        )
        .child(
            div()
                .id(gpui::ElementId::Name(format!("idle-app-{}", session.id).into()))
                .text_size(px(14.0))
                .line_height(px(20.0))
                .child(app_label(
                    &session.app,
                    Some(t!("sessions:lastActive", time = session.last_active.clone())),
                )),
        );
    div()
        .when(!session.supports_remote_control, |row| row.pr(px(36.0)))
        .child(pan::line_with(
            Some(face(&session.user_name, 36.0).into_any_element()),
            body,
            session.supports_remote_control.then(|| {
                icon_action(
                    format!("idle-message-{}", session.id),
                    Icon::ChatText,
                    format!("{} — {}", t!("sessions:message"), session.user_name),
                    Reach::Plain,
                    status,
                    cx.listener(move |page, _, _, cx| page.compose_to_session(id.clone(), cx)),
                )
                .into_any_element()
            }),
        ))
}
