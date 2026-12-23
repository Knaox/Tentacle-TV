//! LA SÉANCE d'un titre : le titre (moteur), son ouverture (moteur), le flux passé au lecteur, et
//! les choix de l'utilisateur (piste audio, sous-titres, qualité) qui la renégocient. Une entité
//! de GPUI : elle notifie à chaque changement ; l'habillage du lecteur la lit.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use gpui::{App, Context, Entity, Subscription};
use tentacle_client::{
    Client, OfflineLocalSource, PlaybackOpening, PlaybackReportsIntent, PlaybackWatchItem, QualityDrop, QualityPreset,
    SourceQuality,
};

use crate::video::Player;

use super::auto_quality::{AutoCap, auto_cap, drop_of, prime, source_quality};
use super::engine::{Failure, OpenRequest, open, quality_ladder, report, tracking_props, watch_item};
use super::group_start::group_start;
use super::native_tracks::{image_subtitle, open_tracks};
use super::opening::{Opening, load_request, step};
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
    /// L'instant demandé par l'adresse (`?start=`), pour la PREMIÈRE ouverture seulement.
    pub start: Option<f64>,
    pub(super) mailbox: Rc<RefCell<Mailbox>>,
    /// Chaque (re)négociation porte un numéro : le résultat d'une négociation dépassée s'écarte.
    pub(super) negotiation: u64,
    closed: bool,
    /// Le fichier GARDÉ lu à la place du réseau (D-9) ; sa progression rangée en dernier.
    pub local: Option<Rc<OfflineLocalSource>>,
    pub(super) local_saved: Option<Instant>,
    /// Watch Together : la salle rejointe est en pause ou attend — la PREMIÈRE ouverture se fait en pause.
    join_paused: bool,
    /// La cible n'a pas de flux (une série, un conteneur) : où le lecteur doit aller (`detour.rs`, M-5).
    pub detour: Option<super::detour::Detour>,
    _subscriptions: [Subscription; 3],
}

/// L'instant demandé, s'il est DANS le film ; au-delà, la reprise ordinaire. PUR.
pub(super) fn asked_start(asked: Option<f64>, runtime: Option<f64>) -> Option<f64> {
    asked.filter(|start| runtime.is_none_or(|runtime| *start < runtime))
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
            // La mesure du débit s'amorce tout de suite : sur un réseau local elle aboutit avant
            // la première décision de flux.
            prime(&task_client).await;
            let loaded = watch_item(&task_client, &item_id).await.map(Rc::new);
            step("watch");
            // Une série, un conteneur : rien à négocier — la scène suit le détour (M-5).
            if let Ok(watch) = &loaded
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
            let asked = this.update(cx, |session, _| asked_start(session.start.take(), runtime));
            let start = group
                .map(|group| group.seconds)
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
                session.watch = Some(loaded);
                cx.notify();
                if known {
                    session.reopen(start, cx);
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

    /// Négocie (ou renégocie) le flux à partir de `start` secondes, puis le passe au lecteur ; la
    /// lecture d'avant est arrêtée côté Jellyfin.
    pub fn reopen(&mut self, start: f64, cx: &mut Context<Self>) {
        let Some(Ok(watch)) = self.watch.clone().filter(|_| self.local.is_none()) else {
            return;
        };
        let client = self.client.clone();
        let (auto, manual_tier, audio_index, subtitle) = (self.auto, self.tier, self.audio, self.subtitle);
        let version = self.version.clone().or_else(|| watch.media_source_id.clone());
        let renegotiation = matches!(self.opening, Opening::Ready);
        self.negotiation += 1;
        let negotiation = self.negotiation;
        self.opening = Opening::Pending;
        cx.notify();
        cx.spawn(async move |this, cx| {
            if renegotiation {
                report(&client, PlaybackReportsIntent::ReportStop).await;
            }
            // « Auto » : le plafond d'après le débit mesuré pour CE titre, pris à l'ouverture —
            // jamais recalculé en lecture continue.
            let cap = if auto {
                auto_cap(&client, &watch.item_id, &watch.item).await
            } else {
                None
            };
            step("cap");
            let request = OpenRequest {
                item_id: watch.item_id.clone(),
                media_source_id: version,
                audio_index,
                // Une IMAGE entre dans la négociation : Jellyfin la laisse au lecteur en lecture
                // directe, l'incruste s'il transcode.
                subtitle_index: image_subtitle(&watch, subtitle),
                start_seconds: start,
                tier: match cap {
                    Some(cap) => cap.preset.bitrate.map(|bitrate| (bitrate, cap.preset.height)),
                    None => manual_tier,
                },
            };
            let outcome = open(&client, tentacle_client::PlaybackProfileRequest::Mpv, &request).await;
            let opening = match outcome {
                Ok(Ok(opening)) => opening,
                refused => {
                    let _ = this.update(cx, |session, cx| {
                        if session.negotiation == negotiation {
                            session.cap = cap;
                            session.opening = match refused {
                                Ok(Err(failure)) => Opening::Refused(failure),
                                Err(code) => Opening::Failed(code),
                                Ok(Ok(_)) => Opening::Pending,
                            };
                            cx.notify();
                        }
                    });
                    return;
                }
            };
            step("negotiated");
            let playback = Box::new(tracking_props(&opening, &watch.item_id, request.audio_index));
            report(&client, PlaybackReportsIntent::ReportPlayback { playback }).await;
            step("reported");
            let tracks = open_tracks(&client, &watch, opening.is_direct_play, audio_index, subtitle).await;
            step("tracks");
            let direct = opening.is_direct_play;
            let passed = this.update(cx, |session, cx| {
                if session.negotiation != negotiation || session.closed {
                    return false;
                }
                let mut load = load_request(&watch, &opening, start, tracks.as_ref());
                load.start_paused = std::mem::take(&mut session.join_paused);
                session.player.update(cx, |player, cx| player.load(load, cx));
                if direct {
                    session.settle_tracks(watch.clone(), audio_index, subtitle, cx);
                }
                true
            });
            if !matches!(passed, Ok(true)) {
                return;
            }
            let presets = quality_ladder(&client, &opening.media_source).await;
            let drop = drop_of(&client, auto, cap, &watch.item, &opening).await;
            let _ = this.update(cx, |session, cx| {
                if session.negotiation == negotiation {
                    session.cap = cap;
                    session.stream = Some(Rc::new(opening));
                    session.opening = Opening::Ready;
                    session.ladder = presets;
                    session.drop = drop;
                    cx.notify();
                }
            });
        })
        .detach();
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
