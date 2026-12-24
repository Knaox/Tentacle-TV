//! La PRÉPARATION des aperçus des titres À L'ÉCRAN — `previewWarm.ts` de la référence : chaque
//! carte qui a un aperçu se signale quand elle est PEINTE dans la fenêtre (160 points de marge
//! en hauteur : la carte du prochain cran de défilement) ; quand la page se pose (450 ms sans
//! nouveau titre), les titres visibles partent au serveur (`trailers.previewWarm`), 40 au plus,
//! les derniers apparus d'abord. Un titre part deux fois au plus en dix minutes (la seconde 5 s
//! plus tard), jamais s'il a déjà sa réponse ; un refus suspend tout 10 s. Les aperçus déjà prêts
//! entrent dans la mémoire des cartes : leur survol n'a plus rien à demander (D-5).
//!
//! Rien au repos : une minuterie seulement quand un envoi est dû.
use std::collections::HashMap;
use std::time::{Duration, Instant};

use gpui::{App, Bounds, Global, Pixels, Size, Task};

use super::{ask, drive::now_ms};
use crate::cards::shared;
use crate::{engine, i18n};

const SETTLE: Duration = Duration::from_millis(450);
const FOLLOW_UP: Duration = Duration::from_secs(5);
const WINDOW: Duration = Duration::from_secs(600);
const BACKOFF: Duration = Duration::from_secs(10);
const MARGIN: f32 = 160.0;
const MAX_SUBJECTS: usize = 40;
/// Une carte est « visible » si elle a été peinte dans la fenêtre depuis ce temps.
const FRESH: Duration = Duration::from_millis(1500);
/// La clé de la capacité côté moteur.
const FEATURE: &str = "discovery.trailerPreviewWarm";

#[derive(Default)]
struct WarmTracker {
    /// Titre → (vu pour la première fois, vu peint pour la dernière fois).
    visible: HashMap<String, (Instant, Instant)>,
    /// Titre → (envois dans la fenêtre, dernier envoi).
    sent: HashMap<String, (u8, Instant)>,
    timer: Option<Task<()>>,
    sending: bool,
    changed_while_sending: bool,
    paused_until: Option<Instant>,
}

impl Global for WarmTracker {}

/// Où une carte compte pour visible, dans cette fenêtre.
pub fn region(viewport: Size<Pixels>) -> Bounds<Pixels> {
    let margin = gpui::px(MARGIN);
    Bounds::from_corners(
        gpui::point(gpui::px(0.0), -margin),
        gpui::point(viewport.width, viewport.height + margin),
    )
}

/// Une carte de ce titre vient d'être peinte en `bounds` dans une fenêtre de taille `viewport` :
/// `item_id` est l'identifiant Jellyfin du titre, ou la clé TMDB d'une case d'extension.
pub fn seen(item_id: &str, bounds: Bounds<Pixels>, viewport: Size<Pixels>, cx: &mut App) {
    let top = f32::from(bounds.origin.y);
    let bottom = top + f32::from(bounds.size.height);
    let left = f32::from(bounds.origin.x);
    let right = left + f32::from(bounds.size.width);
    let on_screen = bottom > -MARGIN
        && top < f32::from(viewport.height) + MARGIN
        && right > 0.0
        && left < f32::from(viewport.width);
    if !on_screen {
        return;
    }
    let now = Instant::now();
    let tracker = cx.default_global::<WarmTracker>();
    let appeared = match tracker.visible.get_mut(item_id) {
        Some(entry) if now.duration_since(entry.1) < FRESH => {
            entry.1 = now;
            false
        }
        Some(entry) => {
            *entry = (now, now);
            true
        }
        None => {
            tracker.visible.insert(item_id.to_owned(), (now, now));
            true
        }
    };
    if appeared {
        schedule(SETTLE, cx);
    }
}

fn schedule(delay: Duration, cx: &mut App) {
    let task = cx.spawn(async move |cx| {
        cx.background_executor().timer(delay).await;
        cx.update(flush);
    });
    cx.default_global::<WarmTracker>().timer = Some(task);
}

/// Quand ce titre peut repartir (`eligibleAt`).
fn eligible_at(record: Option<&(u8, Instant)>, now: Instant) -> Instant {
    match record {
        Some((count, at)) if now.duration_since(*at) < WINDOW => {
            if *count < 2 {
                *at + FOLLOW_UP
            } else {
                *at + WINDOW
            }
        }
        _ => now,
    }
}

/// Les titres visibles à envoyer maintenant (40 au plus), et quand regarder de nouveau.
fn next_batch(tracker: &WarmTracker, settled: impl Fn(&str) -> bool, now: Instant) -> (Vec<String>, Option<Instant>) {
    let mut latest: Vec<(&String, Instant)> = tracker
        .visible
        .iter()
        .filter(|(_, (_, last))| now.duration_since(*last) < FRESH)
        .map(|(id, (first, _))| (id, *first))
        .collect();
    latest.sort_by_key(|entry| std::cmp::Reverse(entry.1));
    let (mut batch, mut next) = (Vec::new(), None::<Instant>);
    for (id, _) in latest {
        if settled(id) {
            continue;
        }
        let at = eligible_at(tracker.sent.get(id), now);
        if at > now {
            next = Some(next.map_or(at, |n| n.min(at)));
        } else if batch.len() < MAX_SUBJECTS {
            batch.push(id.clone());
        } else {
            next = Some(now + SETTLE);
        }
    }
    (batch, next)
}

fn flush(cx: &mut App) {
    let now = Instant::now();
    let tracker = cx.default_global::<WarmTracker>();
    tracker.timer = None;
    if tracker.sending {
        tracker.changed_while_sending = true;
        return;
    }
    if let Some(until) = tracker.paused_until.filter(|until| *until > now) {
        schedule(until - now, cx);
        return;
    }
    let shared = shared::shared(cx);
    let enabled = shared
        .read(cx)
        .preview_settings()
        .is_none_or(|settings| settings.enabled);
    if !enabled || !shared::feature_available(cx, FEATURE) || !engine::is_installed(cx) {
        return;
    }
    // Derrière une autre app, rien ne se prépare ; on y revient.
    if !crate::front::present(cx) {
        return schedule(BACKOFF, cx);
    }
    let at = now_ms();
    let (batch, next) = {
        let answers = shared.read(cx);
        let tracker = cx.global::<WarmTracker>();
        next_batch(tracker, |id| answers.kept_preview_answer(id, at).is_some(), now)
    };
    if batch.is_empty() {
        if let Some(next) = next {
            schedule(next.saturating_duration_since(now).max(Duration::from_millis(50)), cx);
        }
        return;
    }
    let tracker = cx.default_global::<WarmTracker>();
    tracker
        .visible
        .retain(|_, (_, last)| now.duration_since(*last) < WINDOW);
    tracker.sent.retain(|_, (_, sent)| now.duration_since(*sent) < WINDOW);
    for id in &batch {
        let record = tracker.sent.entry(id.clone()).or_insert((0, now));
        *record = (record.0 + 1, now);
    }
    tracker.sending = true;
    tracker.changed_while_sending = false;
    let client = engine::client(cx);
    let lang = i18n::current_lang().code().to_owned();
    // Les titres de la bibliothèque par leur identifiant, ceux des cases d'extension par leur clé
    // TMDB (« movie:603 ») : deux demandes au plus, une réponse.
    let (titles, items): (Vec<String>, Vec<String>) = batch.into_iter().partition(|id| id.contains(':'));
    cx.spawn(async move |cx| {
        let mut answers = Vec::new();
        if !items.is_empty() {
            answers.push(ask::warm(&client, items, &lang).await);
        }
        if !titles.is_empty() {
            answers.push(ask::warm_titles(&client, titles, &lang).await);
        }
        cx.update(|cx| landed(merged(answers), at, cx));
    })
    .detach();
}

/// Les réponses d'un envoi en une : répondu si TOUTES l'ont été, les aperçus prêts de chacune.
fn merged(answers: Vec<Option<tentacle_client::PreviewWarm>>) -> Option<tentacle_client::PreviewWarm> {
    let mut all = tentacle_client::PreviewWarm {
        answered: true,
        ready: Vec::new(),
    };
    for answer in answers {
        let answer = answer?;
        all.answered &= answer.answered;
        all.ready.extend(answer.ready);
    }
    Some(all)
}

/// La réponse : les aperçus prêts entrent dans la mémoire des cartes ; le prochain regard.
fn landed(answer: Option<tentacle_client::PreviewWarm>, at: f64, cx: &mut App) {
    let answered = answer.as_ref().is_some_and(|warm| warm.answered);
    if let Some(warm) = answer {
        let shared = shared::shared(cx);
        shared.update(cx, |shared, _| {
            for ready in warm.ready {
                let ttl = match &ready.outcome {
                    tentacle_client::TrailerPreviewOutcome::Found { ttl_ms, .. } => *ttl_ms,
                    tentacle_client::TrailerPreviewOutcome::Missing { ttl_ms, .. } => *ttl_ms,
                };
                if ttl > 0.0 && shared.kept_preview_answer(&ready.item_id, at).is_none() {
                    shared.keep_preview_answer(ready.item_id, ready.outcome, at + ttl);
                }
            }
        });
    }
    let now = Instant::now();
    let tracker = cx.default_global::<WarmTracker>();
    tracker.sending = false;
    if !answered {
        tracker.paused_until = Some(now + BACKOFF);
    }
    let delay = if tracker.changed_while_sending {
        SETTLE
    } else {
        FOLLOW_UP
    };
    schedule(delay, cx);
}
