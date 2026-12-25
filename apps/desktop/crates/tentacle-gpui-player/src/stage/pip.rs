//! L'IMAGE DANS L'IMAGE depuis le lecteur : réduire (bouton, touche I) prête la couche vidéo à la
//! fenêtre PiP et REND la page d'où l'on vient — la lecture SURVIT à la navigation (la séance, le
//! suivi et la coquille continuent). « Revenir au lecteur » rouvre la route du titre ; fermer la
//! fenêtre PiP arrête la lecture.

use gpui::{Context, Window};
use tentacle_gpui_kit::{arrival, route};

use super::PlayerStage;
use crate::contract::{PipMode, PipRequest};
use crate::pip::PipLabels;

mod cover;
mod keys;

/// Une lecture réduite en incrustation.
#[derive(Clone, Copy, Debug)]
pub(super) struct PipSession {
    /// Le lecteur a QUITTÉ le plein écran pour le PiP : il y revient au retour.
    fullscreen: bool,
    /// Le moment de la réduction : le I qui l'a demandée, encore tenu, ne la défait pas (`keys.rs`).
    since: std::time::Instant,
}

/// Le ratio de départ de la fenêtre PiP (celui de l'image le remplace dès l'ouverture).
const PIP_RATIO: f64 = 16.0 / 9.0;

/// L'image grandit de sa place quand c'est la ROUTE du film qui la rappelle. Windows : pas encore éprouvé, elle y revient
/// d'un coup.
const GROWS_ON_ITS_ROUTE: bool = cfg!(any(target_os = "macos", target_os = "linux"));

impl PlayerStage {
    /// Une lecture est réduite : quitter la route du lecteur ne la ferme pas.
    pub(super) fn in_pip(&self) -> bool {
        self.pip.is_some()
    }

    /// Réduire en incrustation : la couche vidéo passe à la fenêtre PiP, la page d'avant revient.
    pub(crate) fn reduce(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        if !playing.player.read(cx).supports_pip() {
            return;
        }
        let fullscreen = super::fullscreen_scope::leaves_for_pip(window.is_fullscreen());
        // Linux : la fenêtre PiP s'ouvre sur l'écran de l'application, et l'image s'envolera de sa
        // place dans CETTE fenêtre (lue avant de quitter le plein écran), puis y reviendra — la
        // scène la redit à chacun de ses changements tant que le PiP est ouvert.
        #[cfg(target_os = "linux")]
        {
            crate::video::Player::pip_home(window, band_points(), cx);
            watch_main_bounds(window, cx);
        }
        if fullscreen {
            window.toggle_fullscreen();
        }
        // La largeur choisie (molette, bord tiré) : retenue sur l'appareil, d'un lancement à
        // l'autre (`pip/remembered.rs`) ; sans stockage, celle du PiP d'avant ; jamais choisie,
        // celle de la référence (ancré : 28 % de la fenêtre, 320 au moins — `initialPipSize`).
        let window_width = f64::from(f32::from(window.viewport_size().width));
        let width = crate::pip::remembered::width(cx)
            .or(self.pip_width)
            .unwrap_or_else(|| crate::pip::geometry::initial_width(true, 0.0, window_width));
        let request = PipRequest {
            mode: PipMode::Docked,
            width,
            height: width / PIP_RATIO,
        };
        let labels = PipLabels {
            title: pip_title(playing, cx),
        };
        let player = playing.player.clone();
        crate::video::Player::set_pip_page(window);
        player.update(cx, |player, cx| player.enter_pip(request, &labels, cx));
        if !player.read(cx).state().pip_active {
            // La fenêtre PiP n'a pas pu s'ouvrir : rien ne change.
            if fullscreen {
                window.toggle_fullscreen();
            }
            return;
        }
        self.pip = Some(PipSession {
            fullscreen,
            since: std::time::Instant::now(),
        });
        self.chrome.panel = None;
        super::lights::restore();
        #[cfg(windows)]
        watch_main_bounds(window, cx);
        // L'image s'envole de sa place : la page, dessous, paraît d'un coup.
        arrival::set_film_apart(true);
        if !route::back(cx) {
            route::replace("/", cx);
        }
        // La page revient « sans rien de focalisé » : le `body` de la référence est ici le focus
        // propre au PiP (la coquille reprendrait sinon le sien) ; Espace y met le PiP en pause
        // (`keys.rs`, où I revient au lecteur), un clic sur un bouton ou un champ le lui retire.
        window.focus(&self.pip_focus, cx);
        cx.notify();
    }

    /// La fenêtre PiP se ferme : `restore` — « Revenir au lecteur » ; sinon la lecture s'arrête.
    pub(super) fn on_pip_closed(&mut self, restore: bool, cx: &mut Context<Self>) {
        let route = route::current(cx).path.clone();
        crate::video::mpv::trace::line(
            "stage",
            || serde_json::json!({ "pipClosed": restore, "inPip": self.pip.is_some(), "route": route }),
        );
        let Some(session) = self.pip.take() else { return };
        let Some(playing) = &self.playing else { return };
        self.pip_width = playing.player.read(cx).last_pip_width().or(self.pip_width);
        if restore {
            self.fullscreen_due = session.fullscreen;
            route::navigate(format!("/watch/{}", playing.target.item_id), cx);
        } else if !route::current(cx).path.starts_with("/watch/") {
            self.close_because("pip-closed", cx);
        }
        cx.notify();
    }

    /// Rendue au lecteur, l'incrustation est à la place de la vidéo (macOS) : la page du lecteur s'ouvre SOUS elle, et
    /// elle ne lui rend l'image qu'une fois cette page à l'écran (`video/pip_motion.rs`).
    pub(super) fn on_pip_grown(&mut self, cx: &mut Context<Self>) {
        self.on_pip_closed(true, cx);
    }

    /// Un échec ne se lit pas dans la fenêtre PiP (elle n'a que son attente) : la lecture revient dans
    /// la page, où l'écran d'échec dit sa cause et propose « Réessayer » (M-5).
    pub(super) fn leave_pip_for_problem(&mut self, cx: &mut Context<Self>) {
        if !self.in_pip() {
            return;
        }
        let Some(item_id) = self.playing.as_ref().map(|playing| playing.target.item_id.clone()) else {
            return;
        };
        crate::video::mpv::trace::line("stage", || serde_json::json!({ "pipLeftFor": "problem" }));
        self.fullscreen_due = self.pip.take().is_some_and(|session| session.fullscreen);
        if let Some(playing) = &self.playing {
            playing.player.update(cx, |player, cx| player.exit_pip(true, cx));
        }
        // L'écran d'échec paraît d'un coup lui aussi : la page n'a rien à ouvrir.
        arrival::set_film_apart(true);
        route::navigate(format!("/watch/{item_id}"), cx);
    }

    /// Plus rien ne joue : ni incrustation, ni film à part.
    pub(super) fn forget_pip(&mut self) {
        self.pip = None;
        arrival::set_film_apart(false);
    }

    /// La route du titre réduit est rouverte (un lien, « Lire ») : la vidéo revient dans la page — elle y grandit de sa
    /// place, comme rendue par sa fenêtre.
    pub(super) fn return_from_pip(&mut self, cx: &mut Context<Self>) {
        arrival::set_film_apart(false);
        let Some(session) = self.pip.take() else { return };
        self.fullscreen_due = session.fullscreen;
        if let Some(playing) = &self.playing {
            playing.player.update(cx, |player, cx| {
                if GROWS_ON_ITS_ROUTE {
                    player.grow_back(cx);
                } else {
                    player.exit_pip(true, cx);
                }
            });
        }
        // Les commandes attendent l'image.
        if !GROWS_ON_ITS_ROUTE {
            self.wake(cx);
        }
    }
}

impl PlayerStage {
    /// L'épisode suivant DANS la fenêtre PiP : la séance d'avant se ferme (arrêt rapporté), une
    /// nouvelle s'ouvre sur le MÊME lecteur — la couche reste prêtée, la fenêtre ne bouge pas.
    pub(super) fn chain_in_pip(&mut self, cx: &mut Context<Self>) {
        let Some(playing) = self.playing.take() else { return };
        let next = match &playing.session.read(cx).watch {
            Some(Ok(watch)) => watch.next_episode.as_ref().map(|episode| episode.item_id.clone()),
            _ => None,
        };
        let Some(item_id) = next else {
            self.playing = Some(playing);
            return self.close_because("pip-chain-end", cx);
        };
        self.playing = Some(playing);
        self.play_in_pip(super::WatchTarget::title(item_id), cx);
    }

    /// Une autre lecture DANS la fenêtre PiP (épisode enchaîné, « Lire » ailleurs dans l'app) : la
    /// séance d'avant se ferme (arrêt rapporté), une nouvelle s'ouvre sur le MÊME lecteur.
    pub(super) fn play_in_pip(&mut self, target: super::WatchTarget, cx: &mut Context<Self>) {
        let Some(playing) = self.playing.take() else { return };
        let client = playing.session.read(cx).client();
        playing.session.update(cx, |session, cx| session.release(cx));
        let player = playing.player.clone();
        drop(playing);
        // Ce que la page de départ avait remis était d'un autre titre.
        self.arrived = super::waiting::Arrived::of(cx, &target.item_id);
        self.film = super::film::Film::default();
        self.attach(target, client, player, cx);
        cx.notify();
    }

    /// Le titre de la fenêtre PiP suit la séance (un épisode enchaîné, le titre chargé).
    pub(super) fn sync_pip_title(&self, cx: &mut Context<Self>) {
        let Some(playing) = self.playing.as_ref().filter(|_| self.in_pip()) else {
            return;
        };
        let title = pip_title(playing, cx);
        let poster = match &playing.session.read(cx).watch {
            Some(Ok(watch)) => watch.poster_url.clone(),
            _ => None,
        };
        playing
            .player
            .update(cx, |player, cx| player.set_pip_title(title, poster, cx));
    }
}

/// `pipTitle` : le titre, puis la ligne de l'épisode (`Titre · S1 · É2 — …`).
fn pip_title(playing: &super::Playing, cx: &gpui::App) -> String {
    match &playing.session.read(cx).watch {
        Some(Ok(watch)) => match watch.episode_line.as_deref().filter(|line| !line.is_empty()) {
            Some(line) => format!("{} · {line}", watch.title),
            None => watch.title.clone(),
        },
        _ => String::new(),
    }
}

/// Ce que le PiP pose dans l'application : Espace (pause) et I (revenir au lecteur), et le cache de
/// la page sous lui (L-2).
pub(super) fn install(cx: &mut gpui::App) {
    keys::install(cx);
    cover::register(cx);
    // Linux, vidéo peinte par GPUI (X11) : la carte PiP dans la page.
    #[cfg(target_os = "linux")]
    crate::pip::inpage::register(cx);
}

/// Linux : la hauteur du bandeau de la fenêtre au-dessus du lecteur, en points.
#[cfg(target_os = "linux")]
fn band_points() -> f64 {
    f64::from(f32::from(tentacle_gpui_kit::theme::BAND_HEIGHT))
}

/// Linux : la fenêtre de l'application change (taille, agrandie, plein écran) pendant le PiP — le
/// retour de l'image vise sa place du moment. Une écoute pour la vie de l'app.
#[cfg(target_os = "linux")]
fn watch_main_bounds(window: &mut Window, cx: &mut Context<PlayerStage>) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static WATCHED: AtomicBool = AtomicBool::new(false);
    if WATCHED.swap(true, Ordering::Relaxed) {
        return;
    }
    cx.observe_window_bounds(window, |stage, window, cx| {
        if stage.pip.is_some() {
            crate::video::Player::pip_home(window, band_points(), cx);
            // Ancré dans cette fenêtre, le PiP reprend sa place dans sa nouvelle zone.
            if let Some(playing) = stage.playing.as_ref() {
                playing.player.update(cx, |player, cx| player.pip_home_changed(cx));
            }
        }
    })
    .detach();
}

/// Windows : ancré, le PiP suit la fenêtre principale déplacée ou redimensionnée (macOS : son
/// ancrage natif, `macos_docking.rs`). Une écoute pour la vie de l'app (une seule fenêtre principale).
#[cfg(windows)]
fn watch_main_bounds(window: &mut Window, cx: &mut Context<PlayerStage>) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static WATCHED: AtomicBool = AtomicBool::new(false);
    if WATCHED.swap(true, Ordering::Relaxed) {
        return;
    }
    cx.observe_window_bounds(window, |stage, _, cx| {
        if let Some(playing) = stage.playing.as_ref().filter(|_| stage.pip.is_some()) {
            playing.player.update(cx, |player, _| player.pip_follow_main());
        }
    })
    .detach();
}
