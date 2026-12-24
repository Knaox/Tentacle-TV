//! Ce qu'un pas de la machine APPLIQUE, pour tout hôte (`host.rs`) : demander le flux, la place
//! et le bandeau, monter ou rendre la vidéo, la tenir sur sa première image tant que la
//! mini-carte n'est pas montrée, montrer ou ranger la mini-carte. Rien n'est décidé ici : le pas
//! dit quoi faire. Ce que l'hôte seul sait (son sujet, sa demande, sa place) passe par `host.rs`.
use gpui::{App, Context, Corners, px, size};
use tentacle_client::{PreviewFailure, PreviewPhase, PreviewStep, PreviewTiming};

use super::ask;
use super::drive::{Msg, PreviewDrive};
use super::host::PreviewHost;
use super::motion::{ENTER, EXIT};
use super::port::{self, VideoEvent, VideoRequest};
use crate::{engine, theme};

/// Monte la vidéo du cycle (son flux est connu) au cadre FINAL de la mini-carte : le moteur
/// donne d'abord le flux de DÉPART pour ce cadre (le niveau lu d'avance par le serveur), puis
/// le lecteur l'ouvre — sauf si l'aperçu a été rendu entre-temps.
fn mount<H: PreviewHost>(host: &mut H, timing: &PreviewTiming, cx: &mut Context<H>) {
    let key = host.preview_key();
    let Some(drive) = host.preview_drive() else {
        return;
    };
    let cycle = drive.state.cycle;
    let (Some((of, stream, headers, heights)), Some(placement), Some(window)) =
        (drive.stream.clone(), drive.placement.clone(), drive.window)
    else {
        return;
    };
    if of != cycle || port::port(cx).is_none() || !crate::front::present(cx) {
        return;
    }
    drive.loaded = Some(cycle);
    drive.given_back = false;
    drive.video_since = None;
    let scale = window.update(cx, |_, window, _| window.scale_factor()).unwrap_or(2.0);
    let request = VideoRequest {
        url: String::new(),
        headers: headers.into_iter().map(|header| (header.name, header.value)).collect(),
        start_seconds: timing.start_offset_s,
        // Sans un son tant que rien ne se voit : il vient avec l'image (`give_sound`).
        muted: true,
        volume: super::sound::volume(cx),
        size: size(px(placement.width as f32), px(placement.video_height as f32)),
        corners: Corners::all(theme::RADIUS_LG),
    };
    let frame = (placement.width, placement.video_height);
    let client = engine::client(cx);
    cx.spawn(async move |host, cx| {
        let start = ask::start(&client, stream, heights, frame, f64::from(scale)).await;
        // `…/hls/<vidéo>/master-720.m3u8` : la vidéo et le niveau, sans le jeton.
        let path = start.url.split('?').next().unwrap_or("").to_owned();
        let shown = path.rsplit('/').take(2).collect::<Vec<_>>().join(" ← ");
        super::trace::line(&key, || format!("lecteur : {shown}"));
        let _ = host.update(cx, |host, cx| {
            open(
                host,
                cycle,
                VideoRequest {
                    url: start.url,
                    ..request
                },
                cx,
            );
        });
    })
    .detach();
}

/// Ouvre la vidéo au lecteur, si le cycle l'attend toujours.
fn open<H: PreviewHost>(host: &mut H, cycle: f64, request: VideoRequest, cx: &mut Context<H>) {
    let key = host.preview_key();
    let Some(drive) = host.preview_drive() else {
        return;
    };
    let (Some(window), Some(port)) = (drive.window, port::port(cx)) else {
        return;
    };
    // La carte a pu être quittée pendant qu'on préparait l'adresse : sa vidéo jouerait sans image, son compris.
    let mounted = drive.step.as_ref().is_some_and(|step| step.mounted) && !drive.given_back;
    let ours = drive.loaded == Some(cycle) && drive.state.cycle == cycle && drive.ticket.is_none();
    if !ours || !mounted || !crate::front::present(cx) {
        return;
    }
    let inbox = drive.inbox.clone();
    let owner = cx.entity().downgrade();
    let on_event = Box::new(move |event, cx: &mut App| {
        super::trace::line(&key, || format!("vidéo : {event:?}"));
        if event == VideoEvent::Unseen {
            let _ = owner.update(cx, |host, cx| host.preview_lost_sight(cx));
            return;
        }
        let _ = inbox.try_send(Msg::Video(event));
    });
    let ticket = window
        .update(cx, |_, window, cx| port.request(request, on_event, window, cx))
        .ok();
    if let Some(drive) = host.preview_drive() {
        drive.ticket = ticket;
        drive.held = false;
        give_sound(drive, cx);
    }
}

/// Le son, à l'instant où la bande-annonce se montre, et selon le réglage ; muette avant.
fn give_sound(drive: &PreviewDrive, cx: &mut App) {
    let shown = drive.visible() && crate::front::present(cx);
    if let (Some(ticket), Some(port)) = (drive.ticket, port::port(cx)) {
        port.set_muted(ticket, drive.muted || !shown, cx);
    }
}

/// Le pas courant veut la vidéo montée et elle ne l'est pas encore (la place arrivait après le
/// flux, une réponse préparée) : on la monte.
pub(super) fn mount_if_due<H: PreviewHost>(host: &mut H, cx: &mut Context<H>) {
    let Some(drive) = host.preview_drive() else {
        return;
    };
    let due = drive.step.as_ref().is_some_and(|step| step.mounted) && drive.loaded != Some(drive.state.cycle);
    if let (true, Some(timing)) = (due, drive.timing) {
        mount(host, &timing, cx);
    }
}

/// Rend la vidéo du cycle au lecteur (elle s'arrête, plus rien n'est peint).
pub(super) fn release(drive: &mut PreviewDrive, cx: &mut App) {
    drive.loaded = None;
    drive.video_since = None;
    if let (Some(ticket), Some(port)) = (drive.ticket.take(), port::port(cx)) {
        port.release(ticket, cx);
    }
}

/// Rend le ticket (hôte relâché, navigation, mini-carte fermée) : le cycle en cours est tenu
/// pour « monté » — sa sortie, encore montée le temps du fondu, ne la redemande pas.
pub(super) fn give_back(drive: &mut PreviewDrive, cx: &mut App) {
    drive.loaded = Some(drive.state.cycle);
    drive.given_back = true;
    drive.video_since = None;
    if let (Some(ticket), Some(port)) = (drive.ticket.take(), port::port(cx)) {
        port.release(ticket, cx);
    }
}

/// La souris n'est pas sur nous : la vidéo est rendue, la machine revient au repos.
fn refuse<H: PreviewHost>(host: &mut H, step: PreviewStep, cx: &mut Context<H>) {
    host.preview_mini().go(0.0, EXIT, theme::ease_out());
    if let Some(drive) = host.preview_drive() {
        give_back(drive, cx);
        drive.step = Some(step);
        drive.send(Msg::Hover(false));
    }
    host.preview_refused();
    cx.notify();
}

/// Le pas suivant de la machine : ce qu'il demande, tout de suite.
pub(super) fn apply_step<H: PreviewHost>(
    host: &mut H,
    step: PreviewStep,
    timing: &PreviewTiming,
    at: f64,
    cx: &mut Context<H>,
) {
    let subject = host.preview_subject();
    let Some(drive) = host.preview_drive() else {
        return;
    };
    let state = step.state.clone();
    drive.state = state.clone();
    drive.timing = Some(*timing);
    let wants = state.phase == PreviewPhase::Fetching && state.retry_at.is_none();
    let fresh = wants && drive.fetched != Some((state.cycle, state.attempt));
    // Derrière une autre app, ou sous le Dock : ni recherche, ni préparation. La machine apprend que la carte
    // n'est plus visée ; un vrai mouvement la relancera. Une sortie en cours, elle, va à son terme.
    let asks = state.hovered && (fresh || step.mounted);
    let ours = !asks || (crate::front::present(cx) && crate::front::pointer_is_ours(cx));
    if !ours {
        super::trace::line(&subject, || "la souris n'est pas sur nous : rien ne part".to_owned());
        return refuse(host, step, cx);
    }
    if fresh {
        drive.fetched = Some((state.cycle, state.attempt));
    }
    let loaded = drive.loaded;
    if fresh {
        // Le lecteur se préchauffe pendant que le serveur cherche le flux.
        if let Some(port) = port::port(cx) {
            port.warm(cx);
        }
        host.prepare_preview(cx);
        host.fetch_preview(state.cycle, state.retries, at, cx);
    }
    if state.failure == Some(PreviewFailure::Video) {
        // La vidéo a lâché ici : la réponse qui la désignait n'est plus crue de sitôt.
        crate::cards::shared::shared(cx).update(cx, |shared, _| {
            shared.forget_preview_answer(&subject, at + timing.failure_memory_ms);
        });
    }
    if step.mounted && loaded != Some(state.cycle) {
        mount(host, timing, cx);
    } else if !step.mounted
        && loaded.is_some()
        && let Some(drive) = host.preview_drive()
    {
        release(drive, cx);
    }
    let shown = step.visible;
    // La vidéo prête mais pas encore montrée est TENUE sur sa première image (`hold`) : elle
    // part de là, à la révélation, au lieu d'avoir déjà joué derrière.
    let hold = !shown;
    if let (Some(drive), Some(port)) = (host.preview_drive(), port::port(cx))
        && let Some(ticket) = drive.ticket
        && drive.video_since.is_some()
        && drive.held != hold
    {
        drive.held = hold;
        port.set_paused(ticket, hold, cx);
    }
    let (target, duration) = if shown { (1.0, ENTER) } else { (0.0, EXIT) };
    host.preview_mini().go(target, duration, theme::ease_out());
    if let Some(drive) = host.preview_drive() {
        drive.step = Some(step);
        give_sound(drive, cx);
    }
    host.preview_stepped();
    cx.notify();
}
