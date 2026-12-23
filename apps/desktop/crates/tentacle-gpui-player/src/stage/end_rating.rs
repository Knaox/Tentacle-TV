//! La NOTE de l'épisode qu'on vient de voir, sur l'affiche de fin (`EndCardRatingRow.tsx`,
//! `useEndCardRating`) : son identité est celle de l'ÉPISODE, avec le TMDB de sa SÉRIE (lu sur la
//! fiche de la série — celle de l'épisode ne le porte pas de façon fiable) ; identité incomplète →
//! pas d'étoiles. Poser une étoile tue le décompte de la suite (`CancelNextCountdown` : « je suis
//! encore sur cet écran ») ; la même note recliquée la retire. Coupée en lecture locale, hors ligne,
//! et quand le serveur ne porte pas la note personnelle (`library.personalRating`).
//! Écrit, jamais vu à l'écran sur le profil de Damien : les écritures ne se font que sur `lecteur-test`.

use gpui::{App, Context, Entity, SharedString};
use tentacle_client::{
    FicheAnswer, FicheIntent, LibraryAnswer, LibraryIntent, PersonalAnswer, PersonalIdentity, PersonalIntent,
    PlaybackOverlayGesture, PlayerOverlay, RatingMediaType,
};
use tentacle_gpui_kit::cards::frame::Scale;
use tentacle_gpui_kit::cards::stars::{HoverHalf, Pick, hover_stars};
use tentacle_gpui_kit::{connectivity, i18n, session, t};

use super::PlayerStage;
use crate::chrome::final_card::RatingRow;
use crate::session::Overlay;

/// Des étoiles de 26 points.
const STAR: f32 = 26.0;

#[derive(Default)]
pub(super) struct EndRating {
    /// L'épisode dont l'identité a été demandée (une fois par épisode).
    asked_for: Option<String>,
    identity: Option<PersonalIdentity>,
    /// La note posée (1..10), écriture optimiste comprise.
    pub(super) value: Option<u8>,
    /// Le demi-cran survolé.
    pub(super) hovered: Option<u8>,
    /// « S03E07 » — l'épisode NOTÉ.
    pub(super) episode_code: Option<SharedString>,
}

/// La fonction est-elle là (`useFunctionHere("library.personalRating")`) ?
fn personal_rating_here(cx: &gpui::App) -> bool {
    session::features(cx).is_some_and(|features| {
        features.settled
            && features.features.iter().any(|feature| {
                feature.key == "library.personalRating" && feature.available && feature.provider.is_some()
            })
    })
}

/// Le numéro de saison ou d'épisode d'un titre de Jellyfin.
fn number(item: &serde_json::Value, key: &str) -> Option<f64> {
    item.get(key).and_then(serde_json::Value::as_f64)
}

impl PlayerStage {
    /// La coquille de lecture a changé : l'affiche PLEINE de fin paraît, la note se demande (une fois).
    pub(super) fn on_overlay_changed(&mut self, overlay: &Entity<Overlay>, cx: &mut Context<Self>) {
        let is_final = overlay
            .read(cx)
            .view
            .as_ref()
            .is_some_and(|(view, _)| matches!(view.overlay, PlayerOverlay::NextCard { is_final: true, .. }));
        if is_final {
            self.ensure_end_rating(cx);
        }
        cx.notify();
    }

    /// L'affiche de fin paraît : l'identité de l'épisode vu et sa note, demandées une fois.
    pub(super) fn ensure_end_rating(&mut self, cx: &mut Context<Self>) {
        let Some(playing) = &self.playing else { return };
        let session = playing.session.read(cx);
        let Some(Ok(watch)) = session.watch.as_ref() else {
            return;
        };
        if self.end_rating.asked_for.as_deref() == Some(watch.item_id.as_str()) {
            return;
        }
        let offline = connectivity::offline(cx);
        // Bancs : la rangée sans serveur qui note (elle n'écrit nulle part tant qu'on n'y touche pas).
        #[cfg(feature = "bench")]
        if std::env::var("TENTACLE_BENCH_END_RATING").is_ok() {
            self.end_rating = EndRating {
                asked_for: Some(watch.item_id.clone()),
                identity: Some(PersonalIdentity {
                    media_type: RatingMediaType::Episode,
                    tmdb_id: 1.0,
                    season_number: Some(1.0),
                    episode_number: Some(1.0),
                }),
                value: Some(7),
                hovered: None,
                episode_code: Some("S01E02".into()),
            };
            return;
        }
        if session.local.is_some() || offline || !personal_rating_here(cx) || !watch.is_episode {
            return;
        }
        let (Some(series_id), Some(season), Some(episode)) = (
            watch.series_id.clone(),
            number(&watch.item, "ParentIndexNumber"),
            number(&watch.item, "IndexNumber"),
        ) else {
            return;
        };
        let item_id = watch.item_id.clone();
        let client = session.client();
        self.end_rating = EndRating {
            asked_for: Some(item_id),
            episode_code: Some(format!("S{:02}E{:02}", season as i64, episode as i64).into()),
            ..EndRating::default()
        };
        cx.spawn(async move |stage, cx| {
            let fiche = client
                .ask(LibraryIntent::Fiche(FicheIntent::FicheView { item_id: series_id }))
                .await;
            let tmdb = match fiche {
                Ok(LibraryAnswer::Fiche(FicheAnswer::FicheView(view))) => view.tmdb_id.clone(),
                _ => None,
            };
            let Some(tmdb_id) = tmdb.and_then(|raw| raw.parse::<f64>().ok()).filter(|id| *id > 0.0) else {
                return;
            };
            let identity = PersonalIdentity {
                media_type: RatingMediaType::Episode,
                tmdb_id,
                season_number: Some(season),
                episode_number: Some(episode),
            };
            let score = match client.ask(LibraryIntent::Personal(PersonalIntent::MyRatings {})).await {
                Ok(LibraryAnswer::Personal(PersonalAnswer::MyRatings(rows))) => rows
                    .into_iter()
                    .find(|row| {
                        row.media_type == RatingMediaType::Episode
                            && row.tmdb_id == tmdb_id
                            && row.season_number == season
                            && row.episode_number == episode
                    })
                    .map(|row| row.score),
                _ => None,
            };
            let _ = stage.update(cx, |stage, cx| {
                stage.end_rating.identity = Some(identity);
                stage.end_rating.value = score.map(|score| score.round().clamp(1.0, 10.0) as u8);
                cx.notify();
            });
        })
        .detach();
    }

    /// La rangée de l'affiche de fin, câblée ; `None` tant que l'identité n'est pas connue.
    pub(super) fn end_rating_row(&self, cx: &mut Context<Self>) -> Option<RatingRow> {
        self.end_rating.identity.as_ref()?;
        let rating = &self.end_rating;
        let stage = cx.entity().downgrade();
        let hover = stage.clone();
        let on_hover = move |score: u8| -> HoverHalf {
            let stage = hover.clone();
            Box::new(move |hovered: &bool, _, cx: &mut App| {
                let _ = stage.update(cx, |stage, cx| {
                    // La zone quittée n'efface la prévisualisation que si c'est encore la sienne.
                    if *hovered {
                        stage.hover_end_rating(Some(score), cx);
                    } else if stage.end_rating.hovered == Some(score) {
                        stage.hover_end_rating(None, cx);
                    }
                });
            })
        };
        let on_pick = move |score: u8| -> Pick {
            let stage = stage.clone();
            Box::new(move |_, _, cx: &mut App| {
                let _ = stage.update(cx, |stage, cx| stage.rate_end(score, cx));
            })
        };
        let label = match &rating.episode_code {
            Some(code) => format!("{} — {code}", t!("player:rateJustWatched")),
            None => t!("player:rateJustWatched"),
        };
        Some(RatingRow {
            label: label.into(),
            stars: hover_stars(
                "player-end-rating",
                Scale(1.0),
                STAR,
                rating.value,
                rating.hovered,
                on_hover,
                on_pick,
            ),
            value: rating
                .value
                .map(|score| i18n::tr_with("reco:ratingValue", &[("score", score.to_string())]).into()),
        })
    }

    pub(super) fn hover_end_rating(&mut self, score: Option<u8>, cx: &mut Context<Self>) {
        if self.end_rating.hovered != score {
            self.end_rating.hovered = score;
            cx.notify();
        }
    }

    /// Une étoile cliquée : le décompte de la suite s'arrête, la note se pose (ou se retire).
    pub(super) fn rate_end(&mut self, picked: u8, cx: &mut Context<Self>) {
        let Some(identity) = self.end_rating.identity else {
            return;
        };
        let Some(playing) = &self.playing else { return };
        playing.overlay.update(cx, |overlay, cx| {
            overlay.step(Some(PlaybackOverlayGesture::CancelNextCountdown), cx)
        });
        let client = playing.session.read(cx).client();
        let item_id = playing.target.item_id.clone();
        let previous = self.end_rating.value;
        let next = (previous != Some(picked)).then_some(picked);
        self.end_rating.value = next;
        cx.notify();
        cx.spawn(async move |stage, cx| {
            let intent = match next {
                Some(score) => PersonalIntent::RateItem {
                    identity,
                    score: f64::from(score),
                    jellyfin_item_id: Some(item_id),
                },
                None => PersonalIntent::DeleteRating { identity },
            };
            if client.ask(LibraryIntent::Personal(intent)).await.is_err() {
                let _ = stage.update(cx, |stage, cx| {
                    stage.end_rating.value = previous;
                    cx.notify();
                });
            }
        })
        .detach();
    }
}
