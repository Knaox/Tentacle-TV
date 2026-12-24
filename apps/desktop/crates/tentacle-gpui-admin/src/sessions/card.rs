//! Une LECTURE en cours (`.live` de la maquette) : qui regarde, le titre et l'appareil, le ruban du film à
//! sa place, comment le média arrive, et la main pour intervenir ; dessous, ce que la lecture dit d'elle.
use gpui::{
    AnyElement, Context, Div, InteractiveElement, IntoElement, ParentElement, Pixels, SharedString, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::{
    AdminCommandKind, AdminSessionCard, admin_button_status, admin_format_clock, admin_live_position_ticks,
};
use tentacle_gpui_kit::components::Titled as _;
use tentacle_gpui_kit::ribbon::{Ribbon, RibbonLook, RibbonSource};
use tentacle_gpui_kit::{Icon, bench, icon, t, theme};

use super::SessionsPage;
use super::details::{delivery_chip, facts, guest_tag};
use super::pills::{Reach, command_status, icon_action};
use crate::pan;

/// « Titre — épisode » en UN texte : l'épisode en 500, à l'encre secondaire.
pub(super) fn titled(title: &str, episode: Option<&str>) -> gpui::StyledText {
    let Some(episode) = episode else {
        return gpui::StyledText::new(title.to_owned());
    };
    let text = format!("{title} — {episode}");
    let style = gpui::HighlightStyle {
        color: Some(theme::palette().text_secondary.into()),
        font_weight: Some(theme::WEIGHT_MEDIUM),
        ..Default::default()
    };
    gpui::StyledText::new(text.clone()).with_highlights(vec![(title.len()..text.len(), style)])
}

/// Le titre d'une adresse d'image de Jellyfin (`…/Items/<id>/Images/…`) : le ruban y retrouve ses planches. PUR.
fn item_of(artwork: &str) -> Option<&str> {
    artwork
        .split("/Items/")
        .nth(1)?
        .split('/')
        .next()
        .filter(|id| !id.is_empty())
}

/// Le ruban d'une lecture, à sa place, et ses deux heures dessous.
pub(super) fn progress(artwork: Option<&str>, fallback: &str, position: f64, run: Option<f64>) -> Div {
    let run = run.filter(|run| *run > 0.0);
    let part = run.map_or(0.0, |run| (position / run).min(1.0) as f32);
    let item = artwork.and_then(item_of).unwrap_or(fallback);
    div()
        .min_w_0()
        .child(
            Ribbon::new(RibbonSource::new(item, artwork))
                .look(RibbonLook::Thick)
                .progress(part),
        )
        .child(
            div()
                .mt(px(6.0))
                .flex()
                .justify_between()
                .text_size(px(14.0))
                .line_height(px(18.0))
                .text_color(theme::palette().text_tertiary)
                .child(admin_format_clock(position))
                .children(run.map(admin_format_clock)),
        )
}

/// Le titre et, dessous, « Malo, Apple TV du salon ».
fn who(card: &AdminSessionCard) -> Div {
    let device = card.app.device_name();
    let phrase = if device.is_empty() {
        card.user_name.clone()
    } else {
        format!("{}, {device}", card.user_name)
    };
    let full = match &card.title.episode {
        Some(episode) => format!("{} — {episode}", card.title.title),
        None => card.title.title.clone(),
    };
    div()
        .min_w_0()
        .child(
            div()
                .id(SharedString::from(format!("session-title-{}", card.id)))
                .title(full)
                .truncate()
                .text_size(px(15.0))
                .line_height(px(22.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(theme::palette().text_primary)
                .child(titled(&card.title.title, card.title.episode.as_deref())),
        )
        .child(pan::hint(phrase).truncate())
}

/// Pause ou reprise, message, arrêt ; ou pourquoi l'on ne peut rien.
fn gestures(card: &AdminSessionCard, page: &SessionsPage, cx: &mut Context<SessionsPage>) -> Div {
    let row = div().flex().flex_none().items_center().gap(px(2.0));
    if !card.supports_remote_control {
        return row.child(
            div()
                .id(SharedString::from(format!("session-locked-{}", card.id)))
                .title(t!("sessions:noRemote"))
                .size(px(36.0))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(Icon::LockBold, px(15.0), theme::palette().text_quaternary)),
        );
    }
    let feedback = page.feedback_of(&card.id);
    let status = |commands: &[AdminCommandKind]| admin_button_status(feedback, commands);
    let (command, glyph, label) = if card.is_paused {
        (AdminCommandKind::Unpause, Icon::PlayFill, t!("sessions:resume"))
    } else {
        (AdminCommandKind::Pause, Icon::PauseFill, t!("sessions:pause"))
    };
    let (id, message_id, stop_id) = (card.id.clone(), card.id.clone(), card.id.clone());
    row.child(icon_action(
        format!("session-pause-{}", card.id),
        glyph,
        label,
        Reach::Plain,
        status(&[AdminCommandKind::Pause, AdminCommandKind::Unpause]),
        cx.listener(move |page, _, _, cx| page.playstate(id.clone(), command, cx)),
    ))
    // Une écoute n'a pas d'écran où afficher un message (`sessionOffersMessage`).
    .when(card.offers_message, |row| {
        row.child(icon_action(
            format!("session-message-{}", card.id),
            Icon::ChatText,
            t!("sessions:message"),
            Reach::Plain,
            status(&[AdminCommandKind::Message]),
            cx.listener(move |page, _, _, cx| page.compose_to_session(message_id.clone(), cx)),
        ))
    })
    .child(icon_action(
        format!("session-stop-{}", card.id),
        Icon::Stop,
        t!("sessions:stop"),
        Reach::Danger,
        status(&[AdminCommandKind::Stop]),
        cx.listener(move |page, _, _, cx| page.confirm_stop(stop_id.clone(), cx)),
    ))
}

/// La largeur du nom, à gauche du ruban.
const WHO: Pixels = px(200.0);
/// Le retrait de ce qui se lit sous la ligne : l'avatar et son écart.
const INDENT: Pixels = px(56.0);

/// `narrow` : le ruban passe sous la ligne. `brief` : sans ce que la lecture dit d'elle (l'accueil).
pub fn row(
    card: &AdminSessionCard,
    narrow: bool,
    brief: bool,
    page: &SessionsPage,
    cx: &mut Context<SessionsPage>,
) -> AnyElement {
    let feedback = page.feedback_of(&card.id);
    let position = admin_live_position_ticks(
        card.position_ticks,
        card.position_at,
        card.is_paused,
        page.now,
        page.clock_offset(),
        card.run_time_ticks,
    );
    let ribbon = progress(card.artwork.as_deref(), &card.id, position, card.run_time_ticks);
    let told = feedback.is_some() || card.is_paused;
    let head = div()
        .flex()
        .items_center()
        .gap(px(16.0))
        .child(crate::kit::face(&card.user_name, 40.0))
        .child(if narrow {
            who(card).flex_1()
        } else {
            who(card).w(WHO).flex_none()
        })
        .when(!narrow, |head| head.child(ribbon.flex_1()));
    let ribbon_below =
        narrow.then(|| progress(card.artwork.as_deref(), &card.id, position, card.run_time_ticks).mt(px(12.0)));
    let head = head
        .child(delivery_chip(&card.delivery, None))
        .child(gestures(card, page, cx));
    let state = (told || !brief).then(|| command_status(card.is_paused, feedback));
    div()
        .id(SharedString::from(format!("session-{}", card.id)))
        .relative()
        .children(bench::probe(format!("admin.session.{}", card.user_name)))
        .py(px(14.0))
        .child(head)
        .children(ribbon_below)
        .when(!brief || told, |row| {
            row.child(
                div()
                    .mt(px(8.0))
                    .pl(if narrow { px(0.0) } else { INDENT })
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .text_size(px(13.0))
                    .line_height(px(19.0))
                    .child(
                        div()
                            .flex()
                            .flex_wrap()
                            .items_center()
                            .gap_x(px(12.0))
                            .children(state)
                            .children(guest_tag(card.family_guest_of.as_ref())),
                    )
                    .when(!brief, |more| more.child(facts(card))),
            )
        })
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::item_of;

    #[test]
    fn le_titre_se_lit_dans_l_adresse_de_son_image() {
        let url = "http://jf:8096/base/Items/ab12/Images/Primary?tag=x";
        assert_eq!(item_of(url), Some("ab12"));
        assert_eq!(item_of("http://ailleurs/pochette.jpg"), None);
        assert_eq!(item_of("http://jf/Items//Images"), None);
    }
}
