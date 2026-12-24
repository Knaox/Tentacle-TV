//! Les AVIS du groupe, dits à l'hôte commun (`kit::notice`) : « Groupe en cours sur un autre appareil — Rejoindre
//! ici » (masquable pour ce groupe), « Lecture de groupe en cours — Rejoindre » (une lecture réellement en cours,
//! hors de sa page de lecture), et sur le film l'attente qui dit pourquoi l'image est figée. Les deux premiers ne se
//! croisent jamais ; ni sur un lecteur, ni dans la salle, qui dit déjà tout ça.
use gpui::{App, Entity};
use tentacle_client::{WatchTogetherIntent, WtSessionView, WtToastEffect};
use tentacle_gpui_kit::components::toast;
use tentacle_gpui_kit::notice::{self, Notice, Stage, Weight};
use tentacle_gpui_kit::{Icon, i18n, route, t};

use super::Seat;
use super::page::label_text;

/// Un avis passager du moteur (« X a rejoint »), ou un échec — dit comme tel. Ses clés sont celles de l'espace
/// `watchTogether` (`invitedBy`…).
pub(super) fn say(said: &WtToastEffect, cx: &mut App) {
    let params: Vec<(&str, String)> = said
        .params
        .iter()
        .flatten()
        .map(|(name, value)| (*name, value.clone()))
        .collect();
    let key = if said.key.contains(':') {
        said.key.to_string()
    } else {
        format!("watchTogether:{}", said.key)
    };
    let words = i18n::tr_with(&key, &params);
    if said.kind == "error" {
        toast::failed(cx, words);
    } else {
        toast::show(cx, words);
    }
}

fn elsewhere(view: &WtSessionView, seat: &Entity<Seat>, cx: &App) -> Option<Notice> {
    let place = view.elsewhere.as_ref()?;
    if seat.read(cx).elsewhere_dismissed.as_deref() == Some(place.group_id.as_str()) {
        return None;
    }
    let label = view.elsewhere_label.as_ref()?;
    let (join, dismiss, group) = (seat.downgrade(), seat.downgrade(), place.group_id.clone());
    let notice = Notice::new("wt-elsewhere", Weight::Info, Icon::UsersThree)
        .title(label_text(label))
        .primary(t!("watchTogether:elsewhereJoinHere"), move |_, cx| {
            join.update(cx, |seat, cx| {
                if !seat.busy {
                    seat.ask(WatchTogetherIntent::SessionJoinHere, cx);
                }
            })
            .ok();
        })
        .close(move |_, cx| {
            dismiss
                .update(cx, |seat, cx| {
                    seat.elsewhere_dismissed = Some(group.clone());
                    cx.notify();
                })
                .ok();
            notice::changed(cx);
        });
    Some(notice)
}

fn group_playback(view: &WtSessionView, path: &str, seat: &Entity<Seat>) -> Option<Notice> {
    let room = view.room.as_ref()?;
    let item = room.item_id.as_deref()?;
    let live = room.members.iter().any(|member| member.in_playback) || !room.waiting_for_user_ids.is_empty();
    if !live || path == format!("/watch/{item}") {
        return None;
    }
    let seat = seat.downgrade();
    let notice = Notice::new("wt-group-playback", Weight::Info, Icon::UsersThree)
        .title(t!("watchTogether:groupPlaybackActive"))
        .primary(t!("watchTogether:rejoin"), move |_, cx| {
            seat.update(cx, |seat, cx| seat.ask(WatchTogetherIntent::SessionJoinPlayback, cx))
                .ok();
        });
    Some(notice)
}

/// « En attente de X… », « Synchronisation… », sur le lecteur qui joue le titre de la salle.
fn waiting(view: &WtSessionView, path: &str) -> Option<Notice> {
    let item = path.strip_prefix("/watch/")?;
    if view.room.as_ref()?.item_id.as_deref() != Some(item) {
        return None;
    }
    let label = view.waiting.as_ref()?;
    Some(
        Notice::new("wt-wait", Weight::Info, Icon::UsersThree)
            .title(label_text(label))
            .busy(),
    )
}

fn said(seat: &Entity<Seat>, stage: Stage, cx: &App) -> Option<Notice> {
    let path = route::current(cx).path;
    let view = seat.read(cx).view.clone()?;
    if stage == Stage::Film {
        return waiting(&view, &path);
    }
    // Ni dans la salle, ni avant d'avoir dit qui regarde.
    if super::page::shown(cx) || super::before_the_app(&path) {
        return None;
    }
    elsewhere(&view, seat, cx).or_else(|| group_playback(&view, &path, seat))
}

/// Pose la source ; elle suit la séance.
pub(super) fn install(seat: Entity<Seat>, cx: &mut App) {
    cx.observe(&seat, |_, cx| notice::changed(cx)).detach();
    notice::source(cx, move |stage, _, cx| said(&seat, stage, cx).into_iter().collect());
}
