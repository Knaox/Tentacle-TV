//! Un groupe Watch Together (`WatchGroupCard.tsx`) et la liste des sessions au repos
//! (`IdleSessions.tsx`).
use gpui::{
    Context, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::{
    AdminCommandKind, AdminGroupCard, AdminIdleSession, admin_button_status, admin_live_position_ticks,
};
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::SessionsPage;
use super::card::{HeadingExt, initial, poster, progress, titled};
use super::details::{app_label, delivery_chip, guest_tag};
use super::pills::{PillTone, action_pill, command_status};

pub fn group_card(group: &AdminGroupCard, page: &SessionsPage, cx: &mut Context<SessionsPage>) -> Div {
    let p = theme::palette();
    let feedback = page.feedback_of(&group.group_id);
    let position = admin_live_position_ticks(
        group.position_ticks,
        group.position_at,
        group.is_paused,
        page.now,
        page.clock_offset(),
        group.run_time_ticks,
    );
    let (_, clock) = progress(position, group.run_time_ticks);
    let title = group
        .title
        .as_ref()
        .map_or_else(|| "—".to_owned(), |title| title.title.clone());
    let mut members = div().flex().flex_col().gap(px(8.0));
    for member in &group.members {
        let status = match member.status.as_str() {
            "drift" => t!("sessions:drift", ms = member.drift_ms.unwrap_or(0)),
            other => t!(&format!("sessions:{other}")),
        };
        members = members.child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .child(initial(&member.user_name, 28.0))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(6.0))
                                .text_size(px(14.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.text_primary)
                                .child(member.user_name.clone()),
                        )
                        .child(
                            div()
                                .truncate()
                                .text_size(px(12.0))
                                .text_color(p.text_tertiary)
                                .child(status),
                        ),
                )
                .children(member.delivery.as_deref().map(|kind| delivery_chip(kind, None, true))),
        );
    }
    tentacle_gpui_kit::components::panel()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .p(px(16.0))
        .child(
            div()
                .flex()
                .items_start()
                .gap(px(16.0))
                .when(group.title.is_some(), |head| {
                    head.child(poster(
                        format!("group-art-{}", group.group_id),
                        group.artwork.clone(),
                        60.0,
                        90.0,
                        false,
                    ))
                })
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .child(div().line_clamp(2).text_scale_heading().child(titled(
                            &title,
                            group.title.as_ref().and_then(|title| title.episode.as_deref()),
                        )))
                        .child(
                            div()
                                .mt(px(4.0))
                                .flex()
                                .flex_wrap()
                                .items_center()
                                .gap_x(px(12.0))
                                .text_size(px(12.0))
                                .text_color(p.text_tertiary)
                                .child(t!("sessions:groupOf", count = group.members.len()))
                                .child(command_status(group.is_paused, feedback))
                                .child(clock),
                        ),
                ),
        )
        .child(members)
        .child(group_actions(group, page, cx))
}

/// « Message au groupe » et « Arrêter pour tous » (`WatchGroupCard.tsx`), sous les membres.
fn group_actions(group: &AdminGroupCard, page: &SessionsPage, cx: &mut Context<SessionsPage>) -> Div {
    let p = theme::palette();
    let feedback = page.feedback_of(&group.group_id);
    let status = |commands: &[AdminCommandKind]| admin_button_status(feedback, commands);
    let (message_id, stop_id) = (group.group_id.clone(), group.group_id.clone());
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.0))
        .border_t_1()
        .border_color(p.border_subtle)
        .pt(px(12.0))
        .child(action_pill(
            gpui::ElementId::Name(format!("group-message-{}", group.group_id).into()),
            Some(Icon::ChatText),
            t!("sessions:messageGroup"),
            PillTone::Brand,
            status(&[AdminCommandKind::Message]),
            false,
            (None, Some(t!("sessions:sentShort")), Some(t!("sessions:failedShort"))),
            cx.listener(move |page, _, _, cx| page.compose_to_group(message_id.clone(), cx)),
        ))
        .child(div().flex_1())
        .child(action_pill(
            gpui::ElementId::Name(format!("group-stop-{}", group.group_id).into()),
            Some(Icon::Stop),
            t!("sessions:stopAll"),
            PillTone::Danger,
            status(&[AdminCommandKind::Stop]),
            false,
            (Some(t!("sessions:stopping")), None, None),
            cx.listener(move |page, _, _, cx| page.confirm_group_stop(stop_id.clone(), cx)),
        ))
}

pub fn idle_list(sessions: &[AdminIdleSession], page: &SessionsPage, cx: &mut Context<SessionsPage>) -> Div {
    let p = theme::palette();
    let mut list = tentacle_gpui_kit::components::panel()
        .overflow_hidden()
        .flex()
        .flex_col();
    for (index, session) in sessions.iter().enumerate() {
        list = list.child(
            div()
                .flex()
                .items_center()
                .gap(px(12.0))
                .px(px(16.0))
                .py(px(8.0))
                .when(index > 0, |row| row.border_t_1().border_color(p.border_subtle))
                .child(initial(&session.user_name, 32.0))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(8.0))
                                .text_size(px(14.0))
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(p.text_primary)
                                .child(session.user_name.clone())
                                .children(guest_tag(session.family_guest_of.as_ref())),
                        )
                        .child(div().text_size(px(12.0)).child(app_label(
                            &session.app,
                            Some(t!("sessions:lastActive", time = session.last_active.clone())),
                        ))),
                )
                .when(session.supports_remote_control, |row| {
                    row.child(idle_message(session, page, cx))
                }),
        );
    }
    list
}

/// « Message — Nom » d'une session au repos : la pilule ronde, l'icône seule (`ActionPill iconOnly`).
fn idle_message(
    session: &AdminIdleSession,
    page: &SessionsPage,
    cx: &mut Context<SessionsPage>,
) -> impl gpui::IntoElement {
    let p = theme::palette();
    let status = admin_button_status(page.feedback_of(&session.id), &[AdminCommandKind::Message]);
    let (glyph, ink) = match status {
        tentacle_client::AdminButtonStatus::Done => (Icon::CheckBold, p.status_success_fg),
        tentacle_client::AdminButtonStatus::Error => (Icon::WarningCircleBold, p.status_error_fg),
        tentacle_client::AdminButtonStatus::Busy => (Icon::CircleNotchBold, p.text_secondary),
        tentacle_client::AdminButtonStatus::Idle => (Icon::ChatText, p.text_secondary),
    };
    let id = session.id.clone();
    div()
        .id(gpui::ElementId::Name(format!("idle-message-{}", session.id).into()))
        .size(px(32.0))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded(theme::RADIUS_PILL)
        .bg(p.cta_secondary_bg)
        .cursor_pointer()
        .hover(|style| style.bg(theme::palette().cta_secondary_bg_hover))
        .tooltip(tentacle_gpui_kit::components::tip(format!(
            "{} — {}",
            t!("sessions:message"),
            session.user_name
        )))
        .child(icon(glyph, px(15.0), ink))
        .on_click(cx.listener(move |page, _, _, cx| page.compose_to_session(id.clone(), cx)))
}
