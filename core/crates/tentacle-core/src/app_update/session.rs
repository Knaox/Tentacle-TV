//! L'état d'UN lancement : ce que le pilote a dit (installation, flux, avancement), ce
//! que l'appareil retient, ce que l'utilisateur a demandé. Chaque changement rejoue la
//! règle et publie la vue ; rien ici ne décide à sa place.
//!
//! Un contrôle qui échoue APRÈS un manifeste vérifié ne l'efface pas (rien ne change
//! hors ligne) ; le manifeste, lui, ne survit pas au lancement.

use super::beta::{BETA, CHANNEL_KEY, chosen_channel};
use super::manifest::{Manifest, parse_manifest};
use super::memory::{DeviceMemory, MEMORY_KEY, QUIET_KEY, quiet_on};
use super::rule::{Device, FeedReading, InstallChannel, Phase, RuleInput, Verdict, decide};
pub use super::started::Started;
use super::store_listing::listing_reading;
use super::version::Version;
use super::view::{AppUpdateView, ViewInput, view_of};
use super::{AppUpdateAsset, AppUpdateCommand, AppUpdateEvent, AppUpdatePlan, FeedTold};
use crate::context::CoreContext;
use crate::door::Event;

#[derive(Default)]
pub struct Session {
    pub(super) started: Option<Started>,
    pub(super) feed: FeedReading,
    pub(super) memory: DeviceMemory,
    pub(super) quiet: bool,
    pub(super) device: Device,
    /// Qui joue : le lecteur vidéo, une écoute (Octave). Chacun tient SON signal — l'un
    /// qui s'arrête ne libère pas les avis tant que l'autre joue.
    pub(super) watching: bool,
    pub(super) listening: bool,
    pub(super) progress: Option<f64>,
    pub(super) checking: bool,
    /// Le dernier contrôle a échoué : « offline », « refused » ; vide sinon.
    pub(super) last_check: &'static str,
    /// « Mettre à jour » demandé avant que la copie soit prête : la route à rouvrir.
    pub(super) requested: Option<String>,
    /// La normale annoncée pendant ce lancement : retenue au stockage, pas par la règle
    /// de CE lancement (l'avis ne s'efface pas sous les yeux).
    pub(super) shown_normal: String,
    pub(super) rolled_back: String,
    pub(super) published: Option<AppUpdateView>,
}

pub(super) fn now_seconds(context: &CoreContext) -> i64 {
    context.now_ms() / 1000
}

impl Session {
    pub(super) fn verdict(&self, now: i64) -> Verdict {
        let Some(started) = &self.started else {
            return Verdict {
                reason: "not-started",
                ..Verdict::default()
            };
        };
        decide(&RuleInput {
            current: &started.current,
            current_build: started.current_build,
            feed_channel: &started.feed_channel,
            install: &started.install,
            platform_key: &started.platform_key,
            feed: &self.feed,
            memory: &self.memory,
            quiet: self.quiet,
            now,
            device: self.device,
        })
    }

    pub(super) fn manifest(&self) -> Option<&Manifest> {
        match &self.feed {
            FeedReading::Verified(manifest) => Some(manifest),
            _ => None,
        }
    }

    fn view(&self, now: i64) -> AppUpdateView {
        let fallback = InstallChannel::SelfReplace;
        view_of(&ViewInput {
            enabled: self.started.as_ref().is_some_and(|started| started.enabled),
            current: self.started.as_ref().map(Started::label).unwrap_or_default(),
            install: self.started.as_ref().map_or(&fallback, |started| &started.install),
            feed: &self.feed,
            verdict: &self.verdict(now),
            phase: self.device.phase,
            progress: self.progress,
            retrying: self.device.retrying,
            installing: self.requested.is_some() || self.device.phase == Phase::Applying,
            checking: self.checking,
            last_check: self.last_check,
            rolled_back: &self.rolled_back,
            quiet: self.quiet,
            beta_offered: self.started.as_ref().is_some_and(|started| started.beta_offered),
            beta: self
                .started
                .as_ref()
                .is_some_and(|started| started.feed_channel == BETA),
        })
    }

    fn plan(&self, now: i64) -> AppUpdatePlan {
        let verdict = self.verdict(now);
        let asset = |started: &Started| {
            let asset = self.manifest()?.assets.get(&started.platform_key)?;
            Some(AppUpdateAsset {
                version: verdict.release.clone(),
                url: asset.url.clone(),
                sha256: asset.sha256.clone(),
                size: asset.size,
            })
        };
        AppUpdatePlan {
            prepare: self.started.as_ref().filter(|_| verdict.prepare).and_then(asset),
            install_on_quit: verdict.install_on_quit,
            feed_channel: self
                .started
                .as_ref()
                .map(|started| started.feed_channel.clone())
                .unwrap_or_default(),
        }
    }

    /// Ce qui part au stockage : la mémoire, plus la normale annoncée pendant ce lancement.
    fn stored(&self) -> String {
        let mut memory = self.memory.clone();
        if !self.shown_normal.is_empty() {
            memory.seen_normal.clone_from(&self.shown_normal);
        }
        memory.text()
    }
}

pub(super) fn command(context: &CoreContext, command: AppUpdateCommand) {
    context
        .events
        .emit(&Event::AppUpdate(AppUpdateEvent::Command { command }));
}

/// Publie la vue si elle a changé, et rend le plan du pilote.
pub(super) fn publish(context: &CoreContext) -> AppUpdatePlan {
    let now = now_seconds(context);
    let (changed, plan) = context.with_state(|session: &mut Session| {
        let view = session.view(now);
        let changed = session.published.as_ref() != Some(&view);
        if changed {
            session.published = Some(view.clone());
        }
        (changed.then_some(view), session.plan(now))
    });
    if let Some(view) = changed {
        context
            .events
            .emit(&Event::AppUpdate(AppUpdateEvent::Changed { view: Box::new(view) }));
    }
    plan
}

/// Écrit la mémoire ; un stockage qui refuse ne bloque rien.
pub(super) async fn persist(context: &CoreContext) {
    let text = context.read_state(Session::stored);
    let _ = context.services.store.set(MEMORY_KEY, &text).await;
}

pub async fn start(context: &CoreContext, mut started: Started) -> AppUpdatePlan {
    let store = &context.services.store;
    let memory = DeviceMemory::read(store.get(MEMORY_KEY).await.ok().flatten().as_deref());
    let quiet = quiet_on(store.get(QUIET_KEY).await.ok().flatten().as_deref());
    let chosen = store.get(CHANNEL_KEY).await.ok().flatten();
    started.feed_channel = chosen_channel(&started.feed_channel, started.beta_offered, chosen.as_deref());
    context.with_state(|session: &mut Session| {
        *session = Session {
            started: Some(started),
            memory,
            quiet,
            ..Session::default()
        };
    });
    publish(context)
}

pub async fn feed(context: &CoreContext, told: FeedTold) -> AppUpdatePlan {
    let reading = match told {
        FeedTold::Verified { manifest } => match parse_manifest(&manifest) {
            Ok(manifest) => FeedReading::Verified(Box::new(manifest)),
            Err(error) => FeedReading::Refused(error.code()),
        },
        // La liste des boutiques (non signée) : une installation de boutique seulement.
        FeedTold::Listing { listing } => {
            let target = context.with_state(|session: &mut Session| match session.started.as_ref() {
                Some(Started {
                    install: InstallChannel::Store { store },
                    feed_channel,
                    ..
                }) => Some((store.clone(), feed_channel.clone())),
                _ => None,
            });
            listing_reading(&listing, target)
        }
        FeedTold::Refused { code } => FeedReading::Refused(code),
        FeedTold::Unreachable => FeedReading::Unreachable,
    };
    let moved = context.with_state(|session: &mut Session| {
        session.checking = false;
        let known = matches!(session.feed, FeedReading::Verified(_));
        let FeedReading::Verified(manifest) = reading else {
            session.last_check = if reading == FeedReading::Unreachable {
                "offline"
            } else {
                "refused"
            };
            if !known {
                session.feed = reading;
            }
            return false;
        };
        session.last_check = "";
        let ours = session
            .started
            .as_ref()
            .is_some_and(|s| s.feed_channel == manifest.channel);
        let fresh = ours && manifest.issued_at >= session.memory.last_issued_at;
        let moved = fresh && manifest.issued_at > session.memory.last_issued_at;
        session.memory.accept(if fresh { manifest.issued_at } else { 0 });
        // Un manifeste rejoué ou d'un autre canal ne remplace pas celui qu'on tient.
        if fresh || !known {
            session.feed = FeedReading::Verified(manifest);
        }
        moved
    });
    if moved {
        persist(context).await;
    }
    publish(context)
}

pub fn progress(context: &CoreContext, phase: Phase, progress: Option<f64>, retrying: bool) -> AppUpdatePlan {
    let apply = context.with_state(|session: &mut Session| {
        session.device.phase = phase;
        session.device.retrying = retrying;
        session.progress = progress.filter(|value| value.is_finite());
        match phase {
            // La copie est prête et le bouton avait été pressé : on relance.
            Phase::Ready => session.requested.take(),
            // Un échec lève la demande : pas de relance surprise des heures plus tard.
            Phase::Failed => session.requested.take().and(None),
            _ => None,
        }
    });
    if let Some(route) = apply {
        command(context, AppUpdateCommand::Apply { route });
    }
    publish(context)
}

pub async fn rolled_back(context: &CoreContext, version: &str) {
    let known = context.with_state(|session: &mut Session| {
        if session.started.is_none() || Version::parse(version).is_none() {
            return false;
        }
        session.memory.remember_bad(version);
        version.clone_into(&mut session.rolled_back);
        true
    });
    if known {
        persist(context).await;
        publish(context);
    }
}

pub fn set_playing(context: &CoreContext, on: bool, music: bool) {
    context.with_state(|session: &mut Session| {
        if music {
            session.listening = on;
        } else {
            session.watching = on;
        }
        session.device.playing = session.watching || session.listening;
    });
    publish(context);
}

pub fn view(context: &CoreContext) -> AppUpdateView {
    let now = now_seconds(context);
    context.read_state(|session: &Session| session.view(now))
}
