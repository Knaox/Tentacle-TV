//! La SCÈNE du lecteur : UNE entité pour toute l'app, rendue par la route `/watch/:itemId`. « Lire »
//! d'une carte ou d'une fiche y navigue ; elle demande la séance au
//! moteur (`session::WatchSession`), tient le lecteur (`video::Player`) et rend : l'écran de
//! chargement de la référence jusqu'à la première image, la place de la vidéo, puis l'habillage
//! (`chrome/` : ce qui se dessine ; `actions`, `input` : les gestes ; `render` : l'arbre).
//!
//! Sans lecture ouverte, la scène ne peint RIEN et ne tient aucun lecteur.

pub(crate) mod actions;
mod capsules;
pub(crate) mod cursor;
mod end_rating;
mod episodes;
mod fullscreen_scope;
mod hdr_steps;
pub(crate) mod input;
mod layers;
mod outage;
mod outage_notice;
mod overlay;
mod panels;
mod pip;
mod problem;
mod problem_screen;
mod quality_notice;
pub(crate) mod render;
pub(crate) mod sound;
mod still;
mod system_media;
mod target;
mod trick_sheets;
mod trickplay;
mod waiting;
mod wt_port;

use std::time::Instant;

use gpui::{App, AppContext, Context, Entity, FocusHandle, Global, Subscription, Window};
use tentacle_client::Client;
use tentacle_gpui_kit::route::{self, Chrome};

use crate::chrome::ChromeState;
use crate::contract::PlayerNotice;
use crate::session::still_watching::StillWatching;
use crate::session::{Overlay, WatchSession};
use crate::video::Player;
pub use target::WatchTarget;

struct Playing {
    target: WatchTarget,
    player: Entity<Player>,
    session: Entity<WatchSession>,
    /// La coquille de lecture (passages à sauter, suite), tenue par le moteur.
    overlay: Entity<Overlay>,
    /// « Vous regardez encore ? » (le moteur tient le réglage et l'horloge).
    still: Entity<StillWatching>,
    _observers: [Subscription; 6],
}

pub struct PlayerStage {
    /// Un moteur posé à la main (bancs) ; sinon celui du pont du socle.
    client: Option<Client>,
    playing: Option<Playing>,
    focus: FocusHandle,
    /// L'état de l'habillage (présence, menu ouvert, survol et glisser de la barre).
    chrome: ChromeState,
    /// Le panneau « Épisodes » (saison choisie, réponse du moteur).
    episodes: episodes::EpisodesState,
    /// Le dernier geste (pointeur, touche) : les commandes s'effacent 3 s après, en lecture.
    last_activity: Instant,
    /// Un minuteur de masquage court déjà (un seul à la fois).
    hide_armed: bool,
    /// Les commandes viennent de s'effacer : le curseur se cache à la prochaine image (fenêtre active).
    cursor_hide_pending: bool,
    /// La lecture est réduite en incrustation (elle survit à la navigation).
    pip: Option<pip::PipSession>,
    /// Le focus de la page pendant le PiP (le `body` de la référence) : Espace y met le PiP en pause.
    pip_focus: FocusHandle,
    /// La largeur de vidéo du PiP d'avant (`initialPipSize` : la largeur retenue), pour ce lancement.
    pip_width: Option<f64>,
    /// Au retour d'une incrustation prise en plein écran : y revenir à la prochaine image.
    fullscreen_due: bool,
    /// La fenêtre telle que le lecteur l'a trouvée : il ne rend que le plein écran qu'il a pris.
    fullscreen_scope: fullscreen_scope::FullscreenScope,
    /// L'état « en pause » de la dernière image : son changement réveille les commandes.
    was_paused: bool,
    /// Ce que la page de départ a remis du titre ouvert (titre, ligne, image de l'attente).
    arrived: waiting::Arrived,
    /// « Qualité réduite » : la baisse soumise au moteur, et l'avis à l'écran.
    quality: quality_notice::QualityNotice,
    /// La panne de Jellyfin : sa santé dite par le serveur, le portillon des erreurs, le message.
    outage: outage::OutageState,
    /// L'échec de la lecture : diagnostiqué par cause, son écran et ses gestes.
    problem: problem::ProblemState,
    /// La note de l'épisode vu, sur l'affiche de fin.
    end_rating: end_rating::EndRating,
    /// Watch Together : le port du lecteur vers le moteur de synchronisation du cœur.
    wt: wt_port::WtPort,
    _route: Subscription,
}

struct GlobalStage(Entity<PlayerStage>);

/// Le lecteur de la lecture en cours, s'il y en a une (menu de débogage).
pub(crate) fn current_player(cx: &App) -> Option<Entity<Player>> {
    let stage = cx.try_global::<GlobalStage>()?.0.read(cx);
    stage.playing.as_ref().map(|playing| playing.player.clone())
}

impl Global for GlobalStage {}

/// LA scène du lecteur de l'app. Sa route, `/watch/:itemId`, la rend SEULE dans la fenêtre
/// (`Chrome::Stage` : la coquille ne peint rien derrière) ; quitter la route ferme la lecture.
pub fn stage(cx: &mut App) -> Entity<PlayerStage> {
    if let Some(global) = cx.try_global::<GlobalStage>() {
        return global.0.clone();
    }
    let stage = cx.new(|cx| PlayerStage {
        client: None,
        playing: None,
        focus: cx.focus_handle(),
        chrome: ChromeState::new(Instant::now()),
        episodes: episodes::EpisodesState::default(),
        last_activity: Instant::now(),
        hide_armed: false,
        cursor_hide_pending: false,
        pip: None,
        pip_focus: cx.focus_handle(),
        pip_width: None,
        fullscreen_due: false,
        fullscreen_scope: fullscreen_scope::FullscreenScope::default(),
        was_paused: true,
        arrived: waiting::Arrived::default(),
        quality: quality_notice::QualityNotice::default(),
        outage: outage::OutageState::default(),
        problem: problem::ProblemState::default(),
        end_rating: end_rating::EndRating::default(),
        wt: wt_port::WtPort::default(),
        _route: route::observe(cx, PlayerStage::on_route),
    });
    cx.set_global(GlobalStage(stage.clone()));
    stage
}

/// Pose la scène et sa route. « Lire » d'une carte ou d'une fiche = `route::navigate("/watch/<id>", cx)`.
pub(crate) fn install(cx: &mut App) {
    stage(cx);
    pip::install(cx);
    route::register_with(cx, "/watch/:itemId", Chrome::Stage, |route, params, window, cx| {
        let stage = stage(cx);
        let target = WatchTarget::of(route, params);
        stage.update(cx, |stage, cx| stage.open(target, window, cx));
        stage.into()
    });
}

/// Bancs : un moteur posé à la main (sinon la scène prend celui du pont du socle).
pub fn set_client(client: Client, cx: &mut App) {
    stage(cx).update(cx, |stage, _| stage.client = Some(client));
}

impl PlayerStage {
    /// Ouvre (ou remplace) la lecture. Sans moteur posé : rien.
    pub fn open(&mut self, target: WatchTarget, window: &mut Window, cx: &mut Context<Self>) {
        let engine = tentacle_gpui_kit::engine::is_installed(cx).then(|| tentacle_gpui_kit::engine::client(cx));
        let Some(client) = self.client.clone().or(engine) else {
            return;
        };
        if self.playing.as_ref().is_some_and(|playing| playing.target == target) {
            // Le titre déjà en lecture — réduit en incrustation, il revient dans la page, clavier compris.
            self.return_from_pip(cx);
            self.fullscreen_scope.enter_in(window);
            window.focus(&self.focus, cx);
            return;
        }
        if self.in_pip() {
            // Comme CEF : une lecture lancée pendant le PiP s'y joue, la page parcourue revient.
            self.play_in_pip(target, cx);
            cx.defer(|cx| {
                if !route::back(cx) {
                    route::replace("/", cx);
                }
            });
            return;
        }
        self.close_because("other-title", cx);
        self.fullscreen_scope.enter_in(window);
        self.arrived = waiting::Arrived::of(cx, &target.item_id);
        // D-12 : une lecture s'ouvre, l'aperçu d'une carte (souris dessus ou partie) s'arrête.
        crate::preview::player(cx).update(cx, |preview, cx| preview.release_any(cx));
        let player = cx.new(|cx| Player::new(window, cx));
        // mpv naît juste après la première image de la page d'attente, pendant que le moteur
        // négocie le flux (jamais avant : l'arrivée sur la route reste dans l'image du clic) ; le
        // son gardé sur l'appareil s'y pose aussitôt.
        sound::prepare_next_frame(&player, window, cx);
        self.attach(target, client, player, cx);
        self.claim_system_media(window, cx);
        self.arm_outage(cx);
        self.mount_wt(cx);
        // Les réglages de l'appareil (décodeur, HDR automatique), relus à chaque lecture : Réglages les écrit.
        crate::read_device_settings(cx);
        self.chrome = ChromeState::new(Instant::now());
        self.episodes = episodes::EpisodesState::default();
        self.was_paused = true;
        window.focus(&self.focus, cx);
        self.wake(cx);
        cx.notify();
    }

    /// La séance, la coquille de lecture et leurs écoutes, sur ce lecteur : à l'ouverture, ou
    /// quand l'épisode suivant s'enchaîne DANS la fenêtre PiP (le même lecteur, la couche prêtée).
    fn attach(&mut self, target: WatchTarget, client: Client, player: Entity<Player>, cx: &mut Context<Self>) {
        let item_id = target.item_id.clone();
        let session = cx.new(|cx| WatchSession::open(client.clone(), player.clone(), item_id, cx));
        // La version de la fiche : la séance la négocie à la place de la première source (avant sa tâche).
        session.update(cx, |session, _| session.version = target.version.clone());
        let still = cx.new(|cx| StillWatching::new(client.clone(), player.clone(), cx));
        let overlay = cx.new(|cx| Overlay::new(client, player.clone(), session.clone(), cx));
        let observers = [
            cx.observe(&player, |stage, player, cx| {
                // `useControlsAutoHide` : lecture ↔ pause réarme le masquage.
                let state = player.read(cx).state();
                let (paused, muted, inert) = (state.paused, state.muted || state.volume <= 0.0, !state.started);
                let now = Instant::now();
                if let Some(kind) = stage.chrome.flash_rule.decide(paused, muted, inert, now) {
                    stage.chrome.flash = Some((kind, now));
                }
                if paused != stage.was_paused {
                    stage.was_paused = paused;
                    stage.wake(cx);
                }
                stage.after_player_step(cx);
                cx.notify();
            }),
            cx.observe(&session, |stage, _, cx| {
                stage.sync_pip_title(cx);
                stage.sync_system_media(cx);
                stage.check_quality_drop(cx);
                stage.watch_failures(cx);
                stage.follow_detour(cx);
                stage.render_wt(cx);
                cx.notify();
            }),
            cx.observe(&overlay, |stage, overlay, cx| stage.on_overlay_changed(&overlay, cx)),
            cx.observe(&still, |_, _, cx| cx.notify()),
            cx.subscribe(&overlay, |stage, _, effect, cx| stage.on_overlay_effect(effect, cx)),
            cx.subscribe(&player, |stage, _, notice: &PlayerNotice, cx| {
                stage.on_player_notice(notice, cx)
            }),
        ];
        self.playing = Some(Playing {
            target,
            player,
            session,
            overlay,
            still,
            _observers: observers,
        });
        self.reset_problem();
        self.end_rating = end_rating::EndRating::default();
    }

    /// Ferme la lecture : dernière position et arrêt rapportés, lecteur et mémoire rendus.
    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.close_because("api", cx);
    }

    /// Ferme, et dit pourquoi dans la trace du lecteur (`TENTACLE_VIDEO_TRACE`).
    pub(super) fn close_because(&mut self, reason: &'static str, cx: &mut Context<Self>) {
        if self.playing.is_some() {
            crate::video::mpv::trace::line("stage", || serde_json::json!({ "close": reason }));
        }
        self.pip = None;
        // Plus de lecteur : plus de commandes masquées (le chat de Watch Together revient).
        tentacle_gpui_kit::playback::set_player_controls_visible(cx, true);
        if let Some(playing) = self.playing.take() {
            self.chrome.wake_epoch += 1;
            self.hide_armed = false;
            playing.session.update(cx, |session, cx| session.close(cx));
            self.release_system_media(cx);
            self.unmount_wt(cx);
            playing.player.update(cx, |player, _| crate::hdr::finish(player));
            self.reset_quality_notice();
            cx.notify();
        }
    }

    pub fn is_open(&self) -> bool {
        self.playing.is_some()
    }

    /// Le lecteur et la séance en cours (l'habillage, Watch Together, le panneau de débogage).
    pub fn player(&self) -> Option<&Entity<Player>> {
        self.playing.as_ref().map(|playing| &playing.player)
    }

    pub fn session(&self) -> Option<&Entity<WatchSession>> {
        self.playing.as_ref().map(|playing| &playing.session)
    }
}
