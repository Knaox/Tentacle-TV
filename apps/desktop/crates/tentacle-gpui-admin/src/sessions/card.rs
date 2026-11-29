//! Les cartes de la page (`SessionCard.tsx`, `WatchGroupCard.tsx`, `IdleSessions.tsx`) : une
//! lecture en cours (affiche, titre, qui et sur quoi, la barre qui avance, comment le média arrive,
//! la main pour intervenir), un groupe Watch Together, la liste des sessions au repos.
use gpui::{Context, Div, FontWeight, ParentElement, Styled, div, prelude::FluentBuilder, px, relative};
use tentacle_client::{
    AdminCommandKind, AdminSessionCard, admin_button_status, admin_format_clock, admin_live_position_ticks,
};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::{Icon, icon, t, theme};

use super::SessionsPage;
use super::details::{app_label, guest_tag, playback_details};
use super::pills::{PillTone, action_pill, command_status};

/// L'initiale d'un nom dans son rond (`UserAvatar`).
pub(super) fn initial(name: &str, size: f32) -> Div {
    crate::kit::initial_avatar(name, size)
}

/// L'affiche, ou un aplat avec sa pellicule (sa note de musique) quand elle manque.
pub(super) fn poster(id: String, src: Option<String>, width: f32, height: f32, music: bool) -> Div {
    let p = theme::palette();
    let frame = div()
        .w(px(width))
        .h(px(height))
        .flex_none()
        .rounded(theme::RADIUS_LG)
        .bg(p.surface_3);
    match src {
        Some(url) => frame.child(
            ImageBox::new(id, Some(url))
                .display_size(gpui::size(px(width), px(height)))
                .rounded(theme::RADIUS_LG),
        ),
        None => frame.flex().items_center().justify_center().child(icon(
            if music { Icon::MusicNotes } else { Icon::FilmStrip },
            px(width.min(height) / 3.0),
            p.text_quaternary,
        )),
    }
}

/// « Titre — épisode » en UN texte : l'épisode en 500, à l'encre secondaire (`font-medium`).
pub(super) fn titled(title: &str, episode: Option<&str>) -> gpui::StyledText {
    let Some(episode) = episode else {
        return gpui::StyledText::new(title.to_owned());
    };
    let text = format!("{title} — {episode}");
    let style = gpui::HighlightStyle {
        color: Some(theme::palette().text_secondary.into()),
        font_weight: Some(FontWeight::MEDIUM),
        ..Default::default()
    };
    gpui::StyledText::new(text.clone()).with_highlights(vec![(title.len()..text.len(), style)])
}

/// La barre (`.gauge`) et l'horloge « 12:04 / 1:58:00 ».
pub(super) fn progress(position: f64, run: Option<f64>) -> (f32, String) {
    match run.filter(|run| *run > 0.0) {
        Some(run) => (
            (position / run).min(1.0) as f32,
            format!("{} / {}", admin_format_clock(position), admin_format_clock(run)),
        ),
        None => (0.0, admin_format_clock(position)),
    }
}

fn gauge(fraction: f32) -> Div {
    let p = theme::palette();
    div()
        .h(px(4.0))
        .w_full()
        .rounded(theme::RADIUS_PILL)
        .bg(p.gauge_track)
        .child(
            div()
                .h_full()
                .w(relative(fraction))
                .rounded(theme::RADIUS_PILL)
                .bg(theme::gauge_gradient()),
        )
}

pub fn session_card(card: &AdminSessionCard, page: &SessionsPage, cx: &mut Context<SessionsPage>) -> Div {
    let p = theme::palette();
    let feedback = page.feedback_of(&card.id);
    let position = admin_live_position_ticks(
        card.position_ticks,
        card.position_at,
        card.is_paused,
        page.now,
        page.clock_offset(),
        card.run_time_ticks,
    );
    let (fraction, clock) = progress(position, card.run_time_ticks);
    let paused = card.is_paused;
    let status = |commands: &[AdminCommandKind]| admin_button_status(feedback, commands);
    let title = div()
        .line_clamp(2)
        .text_scale_heading()
        .child(titled(&card.title.title, card.title.episode.as_deref()));
    let who = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(8.0))
        .gap_y(px(4.0))
        .text_size(px(14.0))
        .child(initial(&card.user_name, 24.0))
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .text_color(p.text_primary)
                .child(card.user_name.clone()),
        )
        .children(guest_tag(card.family_guest_of.as_ref()))
        .child(app_label(&card.app, None));
    let mut right = div()
        .min_w_0()
        .flex_1()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(div().child(title).children(card.subline.clone().map(|line| {
            div()
                .truncate()
                .text_size(px(14.0))
                .text_color(p.text_tertiary)
                .child(line)
        })))
        .child(who)
        .child(
            div().flex().flex_col().gap(px(6.0)).child(gauge(fraction)).child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .text_size(px(12.0))
                    .text_color(p.text_tertiary)
                    .child(command_status(paused, feedback))
                    .child(clock),
            ),
        );
    right = if card.from_extension {
        right.child(
            div()
                .text_size(px(12.0))
                .text_color(p.text_tertiary)
                .child(t!("sessions:extensionPlayback")),
        )
    } else {
        right.child(playback_details(card))
    };
    let actions = div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap(px(8.0))
        .border_t_1()
        .border_color(p.border_subtle)
        .pt(px(12.0));
    right = if card.supports_remote_control {
        let id = card.id.clone();
        let stop_id = card.id.clone();
        let message_id = card.id.clone();
        let command = if paused {
            AdminCommandKind::Unpause
        } else {
            AdminCommandKind::Pause
        };
        right.child(
            actions
                .child(action_pill(
                    gpui::ElementId::Name(format!("session-pause-{}", card.id).into()),
                    Some(if paused { Icon::PlayFill } else { Icon::PauseFill }),
                    if paused {
                        t!("sessions:resume")
                    } else {
                        t!("sessions:pause")
                    },
                    PillTone::Neutral,
                    status(&[AdminCommandKind::Pause, AdminCommandKind::Unpause]),
                    false,
                    (None, None, Some(t!("sessions:failedShort"))),
                    cx.listener(move |page, _, _, cx| page.playstate(id.clone(), command, cx)),
                ))
                // Une écoute n'a pas d'écran où afficher un message (`sessionOffersMessage`).
                .when(card.offers_message, |actions| {
                    actions.child(action_pill(
                        gpui::ElementId::Name(format!("session-message-{}", card.id).into()),
                        Some(Icon::ChatText),
                        t!("sessions:message"),
                        PillTone::Brand,
                        status(&[AdminCommandKind::Message]),
                        false,
                        (None, Some(t!("sessions:sentShort")), Some(t!("sessions:failedShort"))),
                        cx.listener(move |page, _, _, cx| page.compose_to_session(message_id.clone(), cx)),
                    ))
                })
                .child(div().flex_1())
                .child(action_pill(
                    gpui::ElementId::Name(format!("session-stop-{}", card.id).into()),
                    Some(Icon::Stop),
                    t!("sessions:stop"),
                    PillTone::Danger,
                    status(&[AdminCommandKind::Stop]),
                    false,
                    (Some(t!("sessions:stopping")), None, None),
                    cx.listener(move |page, _, _, cx| page.confirm_stop(stop_id.clone(), cx)),
                )),
        )
    } else {
        right.child(
            actions
                .gap(px(6.0))
                .text_size(px(12.0))
                .text_color(p.text_tertiary)
                .child(icon(Icon::LockBold, px(12.0), p.text_tertiary))
                .child(t!("sessions:noRemote")),
        )
    };
    let (width, height) = if card.listening { (120.0, 120.0) } else { (80.0, 120.0) };
    tentacle_gpui_kit::components::panel()
        .flex()
        .gap(px(16.0))
        .p(px(16.0))
        .child(poster(
            format!("session-art-{}", card.id),
            card.artwork.clone(),
            width,
            height,
            card.listening,
        ))
        .child(right)
}

pub(super) trait HeadingExt {
    fn text_scale_heading(self) -> Self;
}

impl HeadingExt for Div {
    fn text_scale_heading(self) -> Self {
        use tentacle_gpui_kit::theme::TextScaleExt;
        self.text_scale(theme::HEADING_3)
            .text_color(theme::palette().text_primary)
    }
}
