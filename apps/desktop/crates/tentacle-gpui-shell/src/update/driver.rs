//! Le PILOTE des mises à jour, pour la vie de l'app, sur le fil de l'interface (là où vit
//! le moteur) : il dit au moteur ce qu'il constate (installation, flux, avancement),
//! exécute son PLAN (préparer telle archive, poser à la fermeture) et ses ORDRES
//! (recontrôler, poser et relancer, ouvrir une page). Le réseau et le disque tournent sur
//! l'exécuteur de l'app ; ils ne renvoient ici que des faits (`Report`).
//!
//! Journal : des codes seulement (`[update] …`), jamais une adresse.

use std::path::PathBuf;
use std::time::Duration;

use tentacle_client::Client;
use tentacle_core::app_update::kinds::Phase;
use tentacle_core::app_update::release::check_every_secs;
use tentacle_core::app_update::{
    AppUpdateAnswer, AppUpdateAsset, AppUpdateCommand, AppUpdateIntent, AppUpdatePlan, FeedTold,
};
use tentacle_updater::verify::Expected;
use tokio::sync::mpsc::UnboundedSender;

use super::feed::{DownloadError, Feed, download, read};
use super::install::{Installer, Staged, set_at_quit, set_on_trial};

pub(super) enum Tick {
    Check,
    Retry,
    Healthy,
}

pub(super) enum Report {
    Feed(FeedTold),
    Phase(Phase),
    Progress(f64),
    /// La préparation de la génération donnée a fini : la copie, ou (code, « réessayer ? »).
    Staged(u64, Result<Staged, (&'static str, bool)>),
    Tick(Tick),
}

pub(super) struct Driver {
    pub(super) client: Client,
    /// L'app, pour fermer la lecture et sortir par sa porte avant la pose.
    pub(super) cx: gpui::AsyncApp,
    pub(super) rt: tokio::runtime::Handle,
    pub(super) http: reqwest::Client,
    pub(super) feed: std::sync::Arc<Feed>,
    pub(super) installer: Option<Installer>,
    /// macOS : l'identifiant et l'équipe de l'app en cours (la nouvelle doit avoir les mêmes).
    pub(super) identity: (String, String),
    pub(super) state_dir: PathBuf,
    /// Le nom de la sortie en service (la version ; build compris sur le canal `dev`).
    pub(super) current: String,
    pub(super) reports: UnboundedSender<Report>,
    pub(super) plan: AppUpdatePlan,
    pub(super) staged: Option<Staged>,
    /// La version en cours de préparation.
    pub(super) preparing: Option<String>,
    /// Annule les rapports d'une préparation abandonnée.
    pub(super) generation: u64,
    pub(super) failures: u32,
}

pub(super) fn later(rt: &tokio::runtime::Handle, reports: &UnboundedSender<Report>, delay: Duration, tick: Tick) {
    let reports = reports.clone();
    rt.spawn(async move {
        tokio::time::sleep(delay).await;
        let _ = reports.send(Report::Tick(tick));
    });
}

impl Driver {
    async fn ask(&mut self, intent: AppUpdateIntent) {
        match self.client.ask(intent).await {
            Ok(AppUpdateAnswer::Start(plan) | AppUpdateAnswer::Feed(plan) | AppUpdateAnswer::Progress(plan)) => {
                self.plan = plan;
            }
            Ok(_) => {}
            Err(refused) => eprintln!("[update] refus du moteur : {}", refused.code),
        }
        // Ce que la fermeture posera : la copie prête, si le plan le veut.
        let ready = self.installer.clone().zip(self.staged.clone());
        set_at_quit(ready.filter(|_| self.plan.install_on_quit));
    }

    async fn tell(&mut self, phase: Phase, progress: Option<f64>) {
        let retrying = self.failures > 0;
        self.ask(AppUpdateIntent::Progress {
            phase,
            progress,
            retrying,
        })
        .await;
    }

    fn check(&self) {
        let (http, feed, reports) = (self.http.clone(), self.feed.clone(), self.reports.clone());
        self.rt.spawn(async move {
            let _ = reports.send(Report::Feed(read(&http, &feed).await));
        });
    }

    fn drop_staged(&mut self) {
        self.generation += 1;
        self.preparing = None;
        if let (Some(installer), true) = (&self.installer, self.staged.take().is_some()) {
            tentacle_updater::stage::discard(&installer.install);
        }
    }

    /// Suit le plan du moteur : préparer l'archive demandée, ou abandonner ce qui ne l'est plus.
    async fn follow(&mut self) {
        let wanted = self.plan.prepare.clone();
        let have = self.staged.as_ref().map(|staged| staged.expected.version.clone());
        match wanted {
            Some(asset)
                if have.as_deref() == Some(&asset.version) || self.preparing.as_deref() == Some(&asset.version) => {}
            Some(asset) => self.prepare(asset),
            None if have.is_some() || self.preparing.is_some() => {
                // Retirée du flux, déjà là, revenue en arrière : une copie préparée ne se pose plus.
                self.drop_staged();
                self.tell(Phase::Idle, None).await;
            }
            None => {}
        }
    }

    fn prepare(&mut self, asset: AppUpdateAsset) {
        let Some(installer) = self.installer.clone() else {
            return;
        };
        self.drop_staged();
        self.preparing = Some(asset.version.clone());
        let generation = self.generation;
        let (http, reports, dir, local) = (
            self.http.clone(),
            self.reports.clone(),
            self.state_dir.clone(),
            self.feed.local,
        );
        let expected = Expected {
            version: asset.version.clone(),
            bundle_id: self.identity.0.clone(),
            sha256: asset.sha256.clone(),
            team: self.identity.1.clone(),
        };
        self.rt.spawn(async move {
            let _ = reports.send(Report::Phase(Phase::Downloading));
            let progress = {
                let reports = reports.clone();
                move |done| drop(reports.send(Report::Progress(done)))
            };
            let archive = match download(&http, &asset, &dir, local, &progress).await {
                Ok(archive) => archive,
                Err(DownloadError::Network) => {
                    return drop(reports.send(Report::Staged(generation, Err(("network", true)))));
                }
                Err(DownloadError::Refused(code)) => {
                    return drop(reports.send(Report::Staged(generation, Err((code, code != "bad-url")))));
                }
            };
            let _ = reports.send(Report::Phase(Phase::Staging));
            let work = tokio::task::spawn_blocking(move || {
                let staged = tentacle_updater::stage::stage(&installer.install, &archive, &expected);
                let _ = std::fs::remove_file(&archive);
                staged.map(|path| Staged { path, expected })
            });
            let staged = match work.await {
                Ok(Ok(staged)) => Ok(staged),
                Ok(Err(code)) => {
                    eprintln!("[update] préparation refusée : {code}");
                    Err(("stage", true))
                }
                Err(_) => Err(("stage", true)),
            };
            let _ = reports.send(Report::Staged(generation, staged));
        });
    }

    pub(super) async fn report(&mut self, report: Report) {
        match report {
            Report::Feed(told) => {
                if let FeedTold::Refused { code } = &told {
                    eprintln!("[update] flux refusé : {code}");
                }
                self.ask(AppUpdateIntent::Feed { reading: told }).await;
                self.follow().await;
            }
            Report::Phase(phase) => self.tell(phase, None).await,
            Report::Progress(done) => self.tell(Phase::Downloading, Some(done)).await,
            Report::Staged(generation, _) if generation != self.generation => {}
            Report::Staged(_, Ok(staged)) => {
                eprintln!("[update] {} prête", staged.expected.version);
                (self.staged, self.preparing, self.failures) = (Some(staged), None, 0);
                self.tell(Phase::Ready, Some(1.0)).await;
            }
            Report::Staged(_, Err((code, retry))) => {
                eprintln!("[update] échec : {code}");
                self.preparing = None;
                self.failures += 1;
                self.tell(Phase::Failed, None).await;
                if retry {
                    // Attente doublée à chaque échec, plafonnée : une archive durablement refusée
                    // ne se retélécharge pas toutes les cinq minutes.
                    let base = if self.feed.local { 4 } else { 300 };
                    let delay = (base << self.failures.saturating_sub(1).min(8)).min(6 * 60 * 60);
                    later(&self.rt, &self.reports, Duration::from_secs(delay), Tick::Retry);
                }
            }
            Report::Tick(Tick::Check) => {
                self.check();
                // Le rythme est la règle du moteur : 6 h, une demi-heure sur le canal `dev`.
                let every = Duration::from_secs(check_every_secs(&self.feed.channel));
                later(&self.rt, &self.reports, every, Tick::Check);
            }
            Report::Tick(Tick::Retry) => self.retry(),
            Report::Tick(Tick::Healthy) => {
                // Elle tient : l'ancienne copie peut partir (effacée hors du fil de l'interface).
                set_on_trial(None);
                if let Some(installer) = self.installer.clone() {
                    let current = self.current.clone();
                    self.rt.spawn_blocking(move || installer.mark_healthy(&current, true));
                }
            }
        }
    }

    fn retry(&mut self) {
        if let (None, None, Some(asset)) = (&self.staged, &self.preparing, self.plan.prepare.clone()) {
            self.prepare(asset);
        }
    }

    pub(super) async fn command(&mut self, command: AppUpdateCommand) {
        match command {
            AppUpdateCommand::Check => self.check(),
            // « Recevoir les versions bêta » changé : le flux frère, relu tout de suite (le moteur attend).
            AppUpdateCommand::Channel { channel } => {
                if let Some(feed) = self.feed.sibling(&channel) {
                    eprintln!("[update] canal {channel}");
                    self.feed = std::sync::Arc::new(feed);
                }
                self.check();
            }
            AppUpdateCommand::Retry => self.retry(),
            // Un banc (flux en boucle locale) note la fiche au lieu d'ouvrir la boutique.
            AppUpdateCommand::Open { url } if self.feed.local => super::bench_files::record_open(&self.state_dir, &url),
            AppUpdateCommand::Open { url } => drop(super::open_external(&url)),
            AppUpdateCommand::Apply { route } => {
                let (Some(installer), Some(staged)) = (self.installer.clone(), self.staged.clone()) else {
                    return;
                };
                self.tell(Phase::Applying, Some(1.0)).await;
                // 05/12 : la lecture (rapports de fin compris), le PiP et la séance de Watch Together se
                // ferment proprement AVANT la pose — sinon la lecture continuait jusqu'à la sortie.
                crate::update_ui::settle::before_restart(&self.client, &mut self.cx).await;
                match installer.apply(&staged, Some(&route)) {
                    Ok(()) => {
                        eprintln!("[update] pose de {} et relance", staged.expected.version);
                        // L'assistant attend notre sortie : rien d'autre à poser en partant.
                        set_at_quit(None);
                        set_on_trial(None);
                        // Linux : la porte unique de la sortie (`exit.rs` : rien ne se démonte sous mpv).
                        #[cfg(target_os = "linux")]
                        self.cx.update(crate::exit::request);
                        #[cfg(not(target_os = "linux"))]
                        std::process::exit(0);
                    }
                    Err(code) => {
                        eprintln!("[update] pose impossible : {code}");
                        self.failures += 1;
                        self.tell(Phase::Failed, None).await;
                    }
                }
            }
        }
    }
}
