//! LA SÉANCE d'un titre : le titre (moteur), son ouverture (moteur), le flux passé au lecteur, et
//! les choix de l'utilisateur (piste audio, sous-titres, qualité) qui la renégocient. Une entité
//! de GPUI : elle notifie à chaque changement ; l'habillage du lecteur la lit.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use gpui::{App, Context, Entity, Subscription};
use tentacle_client::{
    Client, OfflineLocalSource, PlaybackOpening, PlaybackWatchItem, QualityDrop, QualityPreset, SourceQuality,
};

use crate::video::Player;

use super::auto_quality::{AutoCap, prime, source_quality};
use super::engine::{Failure, watch_item};
use super::group_start::{asked_start, group_start};
use super::opening::{Opening, step};
use super::reports::{Mailbox, post_stop};

pub struct WatchSession {
    pub(super) client: Client,
    pub(super) player: Entity<Player>,
    pub watch: Option<Result<Rc<PlaybackWatchItem>, Failure>>,
    pub opening: Opening,
    /// L'index Jellyfin de la piste audio demandée.
    pub audio: Option<f64>,
    /// L'index Jellyfin du sous-titre affiché ; `None` : aucun.
    pub subtitle: Option<f64>,
    /// Le palier de qualité (débit total, définition) ; `None` : « Originale ».
    pub tier: Option<(f64, Option<f64>)>,
    /// Les paliers proposés pour la source ouverte (moteur).
    pub ladder: Vec<QualityPreset>,
    /// « Auto » est armé : « Originale », sans choix manuel pour ce titre.
    pub auto: bool,
    /// Le plafond « Auto » posé sur l'ouverture en cours ; `None` : aucun.
    pub cap: Option<AutoCap>,
    /// Pourquoi la qualité baisse pour l'ouverture en cours ; `None` : elle ne baisse pas.
    pub drop: Option<QualityDrop>,
    /// Le flux ouvert (lecture directe ou non, séance de lecture) ; `None` : rien d'ouvert.
    pub stream: Option<Rc<PlaybackOpening>>,
    /// La qualité de la source (définition, plages), pour le menu Qualité.
    pub source: Option<SourceQuality>,
    /// Une autre VERSION du titre que la première (« Autre version » d'un échec) ; `None` : la sienne.
    pub version: Option<String>,
    /// L'instant demandé par l'adresse (`?start=`), s'il est dans le film : la première ouverture en part.
    pub start: Option<f64>,
    /// Le flux passé au lecteur est préparé par le serveur (transcodé).
    pub(super) prepared: bool,
    /// On suit une salle : chaque saut doit tomber à l'image près.
    pub(super) in_group: bool,
    /// Le recul des sauts à remettre à la première image (`opening::lighten_resume`).
    pub(super) backoff_after: Option<f64>,
    /// Le film avance : jusque-là, sa réserve de départ (`link::start_reserve`) ; ensuite, la pleine.
    pub(super) moved: bool,
    /// L'instant du film à sa première image, ou à l'arrivée d'un saut.
    pub(super) landed_at: Option<f64>,
    pub(super) reserve: f64,
    /// Le débit du flux ouvert ; `None` : inconnu, ou une salle, qui garde sa pleine réserve.
    pub(super) film_bps: Option<f64>,
    /// Un flux a été passé au lecteur ; la mesure du débit faite à côté de lui.
    pub(super) passed: bool,
    pub(super) aside: super::aside::Aside,
    /// La dernière image montrée, tenue à l'écran pendant que le même titre se rouvre.
    pub held: Option<std::sync::Arc<gpui::RenderImage>>,
    pub(super) mailbox: Rc<RefCell<Mailbox>>,
    /// Chaque (re)négociation porte un numéro : le résultat d'une négociation dépassée s'écarte.
    pub(super) negotiation: u64,
    pub(super) closed: bool,
    /// Le fichier GARDÉ lu à la place du réseau (D-9) ; sa progression rangée en dernier.
    pub local: Option<Rc<OfflineLocalSource>>,
    pub(super) local_saved: Option<Instant>,
    /// Watch Together : la salle rejointe est en pause ou attend — la PREMIÈRE ouverture se fait en pause.
    pub(super) join_paused: bool,
    /// La cible n'a pas de flux (une série, un conteneur) : où le lecteur doit aller (`detour.rs`, M-5).
    pub detour: Option<super::detour::Detour>,
    _subscriptions: [Subscription; 3],
}

impl WatchSession {
    /// La séance d'un titre : chargée tout de suite, ouverte dès qu'elle est là.
    pub fn open(client: Client, player: Entity<Player>, item_id: String, cx: &mut Context<Self>) -> Self {
        let on_notice = cx.subscribe(&player, Self::heard);
        let on_state = cx.observe(&player, Self::watched);
        // La séance lâchée sans `close` (fenêtre fermée) : le dernier rapport part quand même.
        let on_release = cx.on_release(|this: &mut Self, cx: &mut App| this.finish(cx));
        let task_client = client.clone();
        step("start");
        cx.spawn(async move |this, cx| {
            // Un titre GARDÉ se lit sur le disque, avant toute requête au serveur.
            if let Some(source) = super::local::local_source(&task_client, &item_id, cx).await {
                // La séance du moteur (hors ligne : servie du disque) — Épisodes, Suivant, trickplay (I-10).
                let served = super::local::served_watch(&task_client, &item_id, cx).await;
                let _ = this.update(cx, |session, cx| session.start_local(&item_id, (source, served), cx));
                return;
            }
            // Ce que le survol de « Lire » a demandé : là, ou encore en route.
            let ahead = this.update(cx, |session, _| {
                super::ahead::claim(&item_id, session.version.as_deref(), session.start)
            });
            let ahead = match ahead.ok().flatten() {
                Some(work) => work.await,
                None => None,
            };
            let loaded = match &ahead {
                Some(work) => Ok(work.watch.clone()),
                None => {
                    // Rien de connu sur ce lien : la mesure s'amorce, sans que rien ne l'attende.
                    if this
                        .update(cx, |_, cx| super::link::known(cx).is_none())
                        .unwrap_or(false)
                    {
                        prime(&task_client).await;
                    }
                    watch_item(&task_client, &item_id).await.map(Rc::new)
                }
            };
            step("watch");
            // Une série, un conteneur : rien à négocier — la scène suit le détour (M-5).
            if ahead.is_none()
                && let Ok(watch) = &loaded
                && let Some(detour) = super::detour::of(&task_client, watch).await
            {
                let _ = this.update(cx, |session, cx| {
                    session.detour = Some(detour);
                    cx.notify();
                });
                return;
            }
            // En séance sur ce titre : la position de la SALLE, en pause si elle attend ; sinon l'instant
            // demandé ; sinon la reprise.
            let group = group_start(&task_client, &item_id).await;
            let known = loaded.as_ref().ok();
            let runtime = known.and_then(|watch| watch.runtime_seconds);
            let asked = this.update(cx, |session, _| session.keep_start(runtime));
            // Le groupe a fini ce titre (son heure court sans lecteur) : on ne l'ouvre pas au-delà de sa fin.
            let start = asked_start(group.map(|group| group.seconds), runtime)
                .or(asked.ok().flatten())
                .or(known.and_then(|watch| watch.resume_seconds))
                .unwrap_or(0.0);
            let item = loaded.as_ref().ok().map(|watch| watch.item.clone());
            let opened = this.update(cx, |session, cx| {
                if let Ok(watch) = &loaded {
                    session.audio = watch.default_audio_index;
                    session.subtitle = watch.default_subtitle_index.filter(|index| *index >= 0.0);
                }
                let known = loaded.is_ok();
                session.join_paused = group.is_some_and(|group| group.paused);
                session.in_group = group.is_some();
                session.watch = Some(loaded.map(super::evening::follow));
                cx.notify();
                if known {
                    session.measure_aside(cx);
                    session.reopen_with(start, ahead, cx);
                }
            });
            if let (Ok(()), Some(item)) = (opened, item) {
                let quality = source_quality(&task_client, &item).await;
                let _ = this.update(cx, |session, cx| {
                    session.source = quality;
                    cx.notify();
                });
            }
        })
        .detach();
        Self {
            client,
            player,
            watch: None,
            opening: Opening::Pending,
            audio: None,
            subtitle: None,
            tier: None,
            ladder: Vec::new(),
            auto: true,
            cap: None,
            drop: None,
            stream: None,
            source: None,
            version: None,
            start: None,
            prepared: false,
            in_group: false,
            backoff_after: None,
            moved: false,
            landed_at: None,
            reserve: super::link::FULL_RESERVE,
            film_bps: None,
            passed: false,
            aside: super::aside::Aside::default(),
            held: None,
            mailbox: Rc::new(RefCell::new(Mailbox::default())),
            negotiation: 0,
            closed: false,
            local: None,
            local_saved: None,
            join_paused: false,
            detour: None,
            _subscriptions: [on_notice, on_state, on_release],
        }
    }

    /// Le moteur de la séance (les demandes de l'habillage : épisodes, coquille de lecture).
    pub fn client(&self) -> Client {
        self.client.clone()
    }

    /// Un autre palier de qualité : le flux se renégocie à la position courante.
    pub fn choose_quality(&mut self, preset: QualityPreset, cx: &mut Context<Self>) {
        // L'utilisateur reprend la main : « Auto » se désarme pour ce titre, quel que soit son
        // choix — y compris « Originale ».
        self.auto = false;
        self.tier = preset.bitrate.map(|bitrate| (bitrate, preset.height));
        let at = self.player.read(cx).state().position_seconds.unwrap_or(0.0);
        self.reopen(at, cx);
    }

    /// Le flux ouvert est-il préparé par le serveur (transcodé) ?
    pub fn transcoded(&self) -> bool {
        self.prepared
    }

    /// Le débit du palier RÉELLEMENT servi (plafond « Auto » compris) ; `None` : « Originale ».
    pub fn shown_bitrate(&self) -> Option<f64> {
        match self.cap {
            Some(cap) if self.auto => cap.preset.bitrate,
            _ => self.tier.map(|(bitrate, _)| bitrate),
        }
    }

    /// Ferme la séance : la dernière position, l'arrêt (Jellyfin), le lecteur rendu.
    pub fn close(&mut self, cx: &mut Context<Self>) {
        self.finish(cx);
        self.player.update(cx, |player, cx| player.stop(cx));
    }

    /// Ferme la séance SANS rendre le lecteur (l'épisode suivant s'enchaîne dans la fenêtre PiP) :
    /// la dernière position et l'arrêt partent à Jellyfin, le lecteur garde sa couche.
    pub fn release(&mut self, cx: &mut Context<Self>) {
        self.finish(cx);
    }

    fn finish(&mut self, cx: &mut App) {
        if std::mem::replace(&mut self.closed, true) {
            return;
        }
        self.negotiation += 1;
        let state = self.player.read(cx).state().clone();
        // Lecture locale comme flux : la dernière position et l'arrêt partent en direct (M-12).
        post_stop(&self.mailbox, &self.client, &state, cx);
        if self.local.is_some() {
            self.finish_local((state.position_seconds, state.duration_seconds), cx);
        }
    }
}
