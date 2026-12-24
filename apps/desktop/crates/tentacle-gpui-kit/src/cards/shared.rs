//! Ce que toutes les cartes PARTAGENT : les survols possibles (demandés UNE fois au moteur — la
//! variante, la reprise, la note et la surface en décident, pas le titre) et les notes du compte.
//! Une entité : une carte l'observe, et se redessine quand une note change ou quand les survols
//! arrivent. Le compte change : tout se redemande.
use gpui::{App, AppContext, Context, Entity, Global, Subscription};
use std::collections::HashMap;

use tentacle_client::{
    CardModel, CardOverlay, DeviceIndex, DeviceItemState, Event, OfflineEvent, PersonalIdentity, RatingEntry,
    RatingMediaType, TrailerPreviewOutcome, TrailerPreviewSettings,
};

use super::ask;
use super::overlay_set::{OverlaySet, overlay_inputs, overlay_set};
use crate::{engine, session};

/// La surface d'un survol demandé.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OverlaySurface {
    Poster,
    Landscape,
    /// Le bandeau de la mini-carte d'aperçu.
    Preview,
    /// Une recommandation (« Pour vous », rangées reco de l'accueil) : « Lire » discret, pas de
    /// hors ligne, « Ne plus me proposer » (variante `reco` de `resolveCardOverlay`).
    Reco,
}

pub struct CardShared {
    overlays: Option<OverlaySet>,
    ratings: Vec<RatingEntry>,
    /// Les réglages de l'aperçu (allumé, temps), lus une fois pour toutes les cartes.
    preview_settings: Option<TrailerPreviewSettings>,
    /// Les réponses du serveur gardées le temps qu'elles valent, et les titres dont la vidéo a
    /// lâché (plus crus de sitôt) : par titre, jusqu'à cette heure (ms).
    preview_answers: HashMap<String, (TrailerPreviewOutcome, f64)>,
    preview_failures: HashMap<String, f64>,
    /// Ce que l'appareil garde (L-14) : le bouton « garder » d'une carte le dit. `None` : rien de lu, ou le
    /// hors ligne n'est pas offert ici (séance de profil, serveur qui ne sait pas).
    device: Option<DeviceIndex>,
    /// Une lecture de l'appareil en vol ; `device_again` : un changement est arrivé pendant (une seule relecture).
    device_loading: bool,
    device_again: bool,
    _session: Subscription,
    _offline: Option<Subscription>,
}

struct SharedHandle(Entity<CardShared>);

impl Global for SharedHandle {}

/// L'entité partagée (créée au premier appel ; les survols partent aussitôt).
pub fn shared(cx: &mut App) -> Entity<CardShared> {
    if let Some(handle) = cx.try_global::<SharedHandle>() {
        return handle.0.clone();
    }
    let entity = cx.new(|cx| {
        let mut shared = CardShared {
            overlays: None,
            ratings: Vec::new(),
            preview_settings: None,
            preview_answers: HashMap::new(),
            preview_failures: HashMap::new(),
            device: None,
            device_loading: false,
            device_again: false,
            _session: session::observe(cx, |shared: &mut CardShared, cx| shared.load(cx)),
            // Un transfert fini, un titre retiré : `downloads://changed` — l'appareil se relit.
            _offline: engine::is_installed(cx).then(|| {
                engine::on_event(cx, |shared: &mut CardShared, event, cx| {
                    if matches!(event, Event::Offline(OfflineEvent::Changed)) {
                        shared.load_device(cx);
                    }
                })
            }),
        };
        shared.load(cx);
        shared
    });
    cx.set_global(SharedHandle(entity.clone()));
    entity
}

/// Une fonction du moteur est-elle rendue pour cette session ? (Les capacités décident.)
pub fn feature_available(cx: &App, key: &str) -> bool {
    session::features(cx).is_some_and(|view| {
        view.settled
            && view
                .features
                .iter()
                .any(|feature| feature.key == key && feature.available && feature.provider.is_some())
    })
}

/// « Garder hors ligne » s'offre-t-il ici ? Le serveur le sait faire (`offline.keep`), et ce n'est pas une séance de
/// PROFIL : le hors ligne appartient au compte de l'appareil, une séance de profil n'en voit rien (règle du 21/10,
/// `offlineOwnerOf`). Une seule règle pour les cartes, la bannière de l'accueil et ce qui s'y ajoutera.
pub fn offline_offered(cx: &App) -> bool {
    feature_available(cx, "offline.keep") && session::profile_session(cx).is_none()
}

/// Le titre que la note d'une carte vise (film ou série, par son identifiant TMDB).
pub fn rating_identity(card: &CardModel) -> Option<PersonalIdentity> {
    let media_type = match card.item.r#type.as_str() {
        "Movie" => RatingMediaType::Movie,
        "Series" => RatingMediaType::Series,
        _ => return None,
    };
    let tmdb_id = card.item.provider_id("Tmdb")?.parse::<f64>().ok()?;
    Some(PersonalIdentity {
        media_type,
        tmdb_id,
        season_number: None,
        episode_number: None,
    })
}

fn same_title(row: &RatingEntry, identity: &PersonalIdentity) -> bool {
    row.media_type == identity.media_type
        && row.tmdb_id == identity.tmdb_id
        && row.season_number == 0.0
        && row.episode_number == 0.0
}

impl CardShared {
    /// Le serveur a déjà dit que ce titre n'a pas de bande-annonce.
    pub fn has_no_trailer(&self, subject: &str) -> bool {
        self.kept_preview_answer(subject, super::preview::drive::now_ms())
            .is_some_and(|answer| matches!(answer, TrailerPreviewOutcome::Missing { retry_in_ms: None, .. }))
    }

    fn load(&mut self, cx: &mut Context<Self>) {
        if !engine::is_installed(cx) {
            return;
        }
        self.preview_answers.clear();
        self.preview_failures.clear();
        self.load_device(cx);
        let client = engine::client(cx);
        let rated = feature_available(cx, "library.personalRating");
        let offline = offline_offered(cx);
        cx.spawn(async move |shared, cx| {
            let inputs = overlay_inputs(offline);
            let overlays = ask::card_overlays(&client, inputs)
                .await
                .ok()
                .and_then(|found| <[CardOverlay; 16]>::try_from(found).ok())
                .map(overlay_set);
            let ratings = if rated { ask::my_ratings(&client).await } else { None };
            let _ = shared.update(cx, |shared, cx| {
                if overlays.is_some() {
                    shared.overlays = overlays;
                }
                shared.ratings = ratings.unwrap_or_default();
                cx.notify();
            });
        })
        .detach();
    }

    /// Relit ce que l'appareil garde ; rien ne se redessine si rien n'a changé.
    fn load_device(&mut self, cx: &mut Context<Self>) {
        if !offline_offered(cx) {
            if self.device.take().is_some() {
                cx.notify();
            }
            return;
        }
        if self.device_loading {
            self.device_again = true;
            return;
        }
        self.device_loading = true;
        let client = engine::client(cx);
        cx.spawn(async move |shared, cx| {
            let index = ask::device_index(&client).await;
            let _ = shared.update(cx, |shared, cx| {
                shared.device_loading = false;
                if index.is_some() && shared.device != index {
                    shared.device = index;
                    cx.notify();
                }
                if std::mem::take(&mut shared.device_again) {
                    shared.load_device(cx);
                }
            });
        })
        .detach();
    }

    /// Ce que l'appareil garde d'un film ou d'un épisode (`None` : rien, ou rien de lu).
    pub fn device_state(&self, item_id: &str) -> Option<DeviceItemState> {
        self.device.as_ref()?.item_state(item_id)
    }

    pub fn preview_settings(&self) -> Option<TrailerPreviewSettings> {
        self.preview_settings.clone()
    }

    pub fn set_preview_settings(&mut self, settings: TrailerPreviewSettings) {
        self.preview_settings = Some(settings);
    }

    /// La réponse gardée pour ce titre, si elle vaut encore ; un titre dont la vidéo a lâché
    /// répond « rien » tant que sa mémoire tient.
    pub fn kept_preview_answer(&self, item_id: &str, at: f64) -> Option<TrailerPreviewOutcome> {
        if self.preview_failures.get(item_id).is_some_and(|until| *until > at) {
            return Some(TrailerPreviewOutcome::Missing {
                reason: tentacle_client::PreviewMissReason::NoTrailer,
                retry_in_ms: None,
                ttl_ms: 0.0,
            });
        }
        self.preview_answers
            .get(item_id)
            .filter(|(_, until)| *until > at)
            .map(|(outcome, _)| outcome.clone())
    }

    pub fn keep_preview_answer(&mut self, item_id: String, outcome: TrailerPreviewOutcome, until: f64) {
        self.preview_answers.insert(item_id, (outcome, until));
    }

    /// La vidéo de ce titre a lâché : sa réponse est oubliée, et il n'est plus demandé avant `until`.
    pub fn forget_preview_answer(&mut self, item_id: &str, until: f64) {
        self.preview_answers.remove(item_id);
        self.preview_failures.insert(item_id.to_owned(), until);
    }

    /// Le survol d'une carte : `None` tant que le moteur n'a pas répondu.
    pub fn overlay(&self, surface: OverlaySurface, resume: bool, rateable: bool) -> Option<&CardOverlay> {
        let set = self.overlays.as_ref()?;
        let table = match surface {
            OverlaySurface::Poster => &set.poster,
            OverlaySurface::Landscape => &set.landscape,
            OverlaySurface::Preview => &set.preview,
            OverlaySurface::Reco => &set.reco,
        };
        Some(&table[usize::from(resume)][usize::from(rateable)])
    }

    /// La note posée sur ce titre (1..10).
    pub fn rating_of(&self, identity: &PersonalIdentity) -> Option<u8> {
        self.ratings
            .iter()
            .find(|row| same_title(row, identity))
            .map(|row| row.score.round().clamp(1.0, 10.0) as u8)
    }

    /// Pose (ou retire, si c'est déjà elle) la note d'un titre — par le moteur ; la liste suit sa réponse.
    pub fn pick_rating(&mut self, identity: PersonalIdentity, score: u8, item_id: String, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        let clearing = self.rating_of(&identity) == Some(score);
        cx.spawn(async move |shared, cx| {
            let entry = if clearing {
                ask::delete_rating(&client, identity).await.then_some(None)
            } else {
                ask::rate_item(&client, identity, f64::from(score), item_id)
                    .await
                    .map(Some)
            };
            let Some(entry) = entry else { return };
            let _ = shared.update(cx, |shared, cx| {
                shared.ratings.retain(|row| !same_title(row, &identity));
                shared.ratings.extend(entry);
                cx.notify();
            });
        })
        .detach();
    }
}
