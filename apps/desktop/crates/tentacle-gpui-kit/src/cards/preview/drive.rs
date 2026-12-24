//! Le PILOTE de l'aperçu d'une carte (de tout hôte, `host.rs`) : il rend à la machine du MOTEUR (`previewReduce`) ce qui
//! arrive — survol, mouvement, réponse du serveur, première image — un message à la fois, dans
//! l'ordre, et applique ce que le pas suivant demande (`apply.rs`). Les durées sont celles des
//! temps du moteur (`PreviewTiming`), jamais écrites ici ; la seule minuterie est son échéance.
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use gpui::{AnyWindowHandle, AsyncApp, Context, Subscription, Task, WeakEntity};
use tentacle_client::{
    Client, PreviewEvent, PreviewPanel, PreviewPhase, PreviewPlacement, PreviewState, PreviewStep, PreviewTiming,
    RelayHeader, RelayStream, TrailerPreviewOutcome,
};

use super::ask;
use super::host::PreviewHost;
use super::port::{VideoEvent, VideoTicket};
use crate::cards::{TitleCard, shared};
use crate::{SmolSender, engine, smol_channel};

/// L'heure de la machine, en millisecondes depuis le lancement.
pub fn now_ms() -> f64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_secs_f64() * 1000.0
}

/// Ce qui arrive à l'aperçu d'une carte.
pub enum Msg {
    Hover(bool),
    /// Le pointeur a bougé au-delà du seuil, ou la molette a tourné.
    Move,
    /// La réponse du serveur pour ce cycle.
    Answer(f64, TrailerPreviewOutcome),
    /// Une échéance de la machine (le numéro de la minuterie qui l'a armée).
    Tick(u64),
    Video(VideoEvent),
    /// L'image fixe de la mini-carte est décodée (`StillReady`).
    Still,
}

/// Ce que l'aperçu d'une carte retient d'un pas à l'autre.
pub struct PreviewDrive {
    pub(super) inbox: SmolSender<Msg>,
    _task: Task<()>,
    pub(super) state: PreviewState,
    /// Le dernier pas de la machine (monté, montré, en lecture).
    pub step: Option<PreviewStep>,
    pub placement: Option<PreviewPlacement>,
    pub panel: Option<PreviewPanel>,
    pub ticket: Option<VideoTicket>,
    /// L'instant de la première image de la vidéo montée (son fondu part de là).
    pub video_since: Option<Instant>,
    pub muted: bool,
    /// Le flux du cycle : son numéro, le flux, ses en-têtes, les hauteurs de ses niveaux.
    pub(super) stream: Option<(f64, RelayStream, Vec<RelayHeader>, Vec<f64>)>,
    pub(super) fetched: Option<(f64, f64)>,
    pub(super) loaded: Option<f64>,
    /// Sa vidéo a été rendue pendant ce cycle : ce qui se préparait encore ne s'ouvre pas.
    pub(super) given_back: bool,
    pub(super) asked_panel: bool,
    /// La vidéo est tenue en pause, prête mais pas encore montrée.
    pub(super) held: bool,
    /// Le cycle pour lequel l'image fixe a été dite décodée (une fois par cycle).
    pub(super) still_sent: Option<f64>,
    /// Les temps du dernier pas (le montage différé de la vidéo s'en sert).
    pub(super) timing: Option<PreviewTiming>,
    pub(super) timer: u64,
    pub(crate) window: Option<AnyWindowHandle>,
    /// La navigation rend l'aperçu (`leave.rs`).
    _guards: Subscription,
    /// Échap, fenêtre redimensionnée : posées à la première mini-carte montrée.
    pub(super) window_guards: Option<[Subscription; 2]>,
}

impl PreviewDrive {
    /// Le pilote d'une carte de bibliothèque : ses gardes (`leave.rs`), sa boîte aux lettres.
    pub fn new(cx: &mut Context<TitleCard>) -> Self {
        let guards = super::leave::guards(cx);
        Self::hosted(guards, cx)
    }

    /// Le pilote d'un hôte : sa boîte aux lettres et la tâche qui la lit ; `guards` : ce qui le
    /// rend quoi qu'il arrive (navigation, hôte relâché), posé par l'hôte.
    pub fn hosted<H: PreviewHost>(guards: Subscription, cx: &mut Context<H>) -> Self {
        let (inbox, messages) = smol_channel::<Msg>();
        let client = engine::client(cx);
        let task = cx.spawn(async move |host, cx| {
            while let Ok(msg) = messages.recv().await {
                if process(&client, &host, msg, cx).await.is_none() {
                    break;
                }
            }
        });
        Self {
            inbox,
            _task: task,
            state: PreviewState::default(),
            step: None,
            placement: None,
            panel: None,
            ticket: None,
            video_since: None,
            // Le réglage de l'appareil (`sound.rs`) ; un banc est toujours muet.
            muted: super::sound::muted(cx),
            stream: None,
            fetched: None,
            loaded: None,
            given_back: false,
            asked_panel: false,
            timing: None,
            held: false,
            still_sent: None,
            timer: 0,
            window: None,
            _guards: guards,
            window_guards: None,
        }
    }

    pub fn send(&self, msg: Msg) {
        let _ = self.inbox.try_send(msg);
    }

    /// La mini-carte se montre (la machine est à `Shown`).
    pub fn visible(&self) -> bool {
        self.step.as_ref().is_some_and(|step| step.visible)
    }
}

/// La réponse du serveur → l'évènement de la machine ; `None` : elle ne vaut plus (autre cycle).
fn answer_event(drive: &mut PreviewDrive, of: f64, outcome: TrailerPreviewOutcome, at: f64) -> Option<PreviewEvent> {
    if drive.state.cycle != of || drive.state.phase != PreviewPhase::Fetching {
        return None;
    }
    Some(match outcome {
        TrailerPreviewOutcome::Found {
            stream,
            headers,
            heights,
            ..
        } => {
            drive.stream = Some((of, stream, headers, heights));
            PreviewEvent::StreamFound { at }
        }
        TrailerPreviewOutcome::Missing {
            retry_in_ms: Some(delay),
            ..
        } => PreviewEvent::StreamRetry {
            at,
            retry_at: at + delay,
        },
        TrailerPreviewOutcome::Missing { .. } => PreviewEvent::StreamMissing { at },
    })
}

/// Le message → l'évènement de la machine ; `None` : rien à lui dire.
fn event_of(drive: &mut PreviewDrive, msg: Msg, at: f64) -> Option<PreviewEvent> {
    Some(match msg {
        Msg::Hover(true) => PreviewEvent::Hover { at },
        Msg::Hover(false) => PreviewEvent::Unhover { at },
        Msg::Move => PreviewEvent::Move { at },
        Msg::Answer(of, outcome) => return answer_event(drive, of, outcome, at),
        Msg::Tick(timer) if timer == drive.timer => PreviewEvent::Tick { at },
        Msg::Tick(_) => return None,
        Msg::Video(VideoEvent::Loaded) => PreviewEvent::VideoFragment { at },
        Msg::Still => PreviewEvent::StillReady { at },
        Msg::Video(VideoEvent::FirstFrame) => {
            drive.video_since = Some(Instant::now());
            PreviewEvent::VideoReady { at }
        }
        Msg::Video(VideoEvent::Ended) => PreviewEvent::VideoEnded { at },
        Msg::Video(VideoEvent::Failed) => PreviewEvent::VideoFailed { at },
        Msg::Video(VideoEvent::Preempted | VideoEvent::Unseen) => PreviewEvent::Preempted { at },
    })
}

/// Un message : l'évènement, le pas suivant de la machine (par le moteur), ce qu'il demande, sa
/// prochaine échéance. `None` : l'hôte n'existe plus.
async fn process<H: PreviewHost>(client: &Client, card: &WeakEntity<H>, msg: Msg, cx: &mut AsyncApp) -> Option<()> {
    let at = now_ms();
    // Un nouveau survol relit les réglages de l'appareil (Réglages › Accueil et découverte les
    // change pendant que l'app tourne) ; les messages suivants du cycle lisent ceux gardés —
    // gardés pour TOUTES les cartes (`shared`), de la bibliothèque comme des extensions.
    let fresh = matches!(msg, Msg::Hover(true));
    card.upgrade()?;
    let settings = cx.update(|cx| shared::shared(cx).read(cx).preview_settings().filter(|_| !fresh));
    let settings = match settings {
        Some(settings) => settings,
        None => {
            let Some(read) = ask::settings(client).await else {
                return Some(());
            };
            card.upgrade()?;
            cx.update(|cx| shared::shared(cx).update(cx, |shared, _| shared.set_preview_settings(read.clone())));
            read
        }
    };
    // Aperçus coupés (réglage de l'appareil) : la machine ne démarre pas.
    if !settings.enabled {
        return Some(());
    }
    let timing = settings.timing;
    // Un message qui ne dit rien à la machine (une minuterie périmée, la réponse d'un autre
    // cycle) n'arrête pas le pilote : seul la carte disparue l'arrête.
    let pending = card
        .update(cx, |card, _| {
            let drive = card.preview_drive()?;
            let event = event_of(drive, msg, at)?;
            Some((drive.state.clone(), event))
        })
        .ok()?;
    let Some((state, event)) = pending else {
        return Some(());
    };
    let key = card.update(cx, |card, _| card.preview_key()).ok()?;
    let told = format!("{event:?}");
    let Some(step) = ask::reduce(client, state, vec![event], timing).await else {
        super::trace::line(&key, || format!("{told} → refusé par la porte"));
        return Some(());
    };
    super::trace::line(&key, || {
        format!(
            "{told} → {:?} visible={} monté={}",
            step.state.phase, step.visible, step.mounted
        )
    });
    let deadline = step.deadline;
    card.update(cx, |card, cx| super::video::apply_step(card, step, &timing, at, cx))
        .ok()?;
    arm(card, deadline, at, cx);
    Some(())
}

/// La prochaine échéance de la machine : une minuterie, la seule valable (les précédentes se taisent).
fn arm<H: PreviewHost>(card: &WeakEntity<H>, deadline: Option<f64>, at: f64, cx: &mut AsyncApp) {
    let armed = card.update(cx, |card, _| {
        let drive = card.preview_drive()?;
        drive.timer += 1;
        Some((drive.timer, drive.inbox.clone()))
    });
    let (Ok(Some((timer, inbox))), Some(deadline)) = (armed, deadline) else {
        return;
    };
    let wait = Duration::from_millis((deadline - at).clamp(0.0, 60_000.0) as u64 + 1);
    let executor = cx.background_executor().clone();
    cx.spawn(async move |_| {
        executor.timer(wait).await;
        let _ = inbox.try_send(Msg::Tick(timer));
    })
    .detach();
}
