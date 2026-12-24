//! LES GESTES de la rangée d'actions : ce qu'elle demande au moteur une fois le titre connu (l'épisode
//! qu'une série lance, la note du compte, les bandes-annonces) et ce qu'elle lui dit — bascules,
//! note —, vu tout de suite et défait sur un refus.
use gpui::Context;
use tentacle_client::{FicheTrailers, FicheView, PersonalIdentity, RatingMediaType, UserDataToggle};
use tentacle_gpui_kit::engine::{self, QueryKey, Resource};
use tentacle_gpui_kit::i18n;

use super::{MediaPage, state};
use crate::ask::{self, SeriesPlay};

/// Ce que la rangée d'actions demande en plus de la fiche, une fois le titre connu.
pub struct ActionsState {
    asked_for: Option<String>,
    /// Le titre dont la note a été demandée.
    score_for: Option<String>,
    /// L'épisode que « Lecture » lance pour une série.
    pub series: Resource<Option<SeriesPlay>>,
    /// La note du compte (1 à 10).
    pub score: Resource<Option<f64>>,
    pub trailers: Resource<FicheTrailers>,
    /// Un épisode : la clé TMDB de sa série (sa note s'y rattache).
    pub series_tmdb: Resource<Option<String>>,
    /// La note survolée dans les étoiles (prévisualisation).
    pub hover_score: Option<u8>,
    /// « Vous ne voyez pas les bandes-annonces ? » (REC-3).
    pub hint: super::trailer_hint::HintState,
    /// La version choisie sous la rangée (`DetailVersionPicker`) ; `None` : celle de Jellyfin.
    pub version: Option<String>,
}

impl Default for ActionsState {
    fn default() -> Self {
        Self {
            asked_for: None,
            score_for: None,
            series: Resource::idle(),
            score: Resource::idle(),
            trailers: Resource::idle(),
            series_tmdb: Resource::idle(),
            hover_score: None,
            hint: Default::default(),
            version: None,
        }
    }
}

/// Ce que le compte note : un film ou une série reliés à TMDB (`ratingIdentityForItem`) ; un ÉPISODE,
/// par la clé TMDB de SA SÉRIE, sa saison et son numéro (`episodeRatingIdentityFor`).
pub fn rating_identity(view: &FicheView, series_tmdb: Option<&str>) -> Option<PersonalIdentity> {
    let tmdb = |raw: Option<&str>| raw?.parse::<f64>().ok().filter(|id| *id > 0.0);
    let (media_type, tmdb_id, season_number, episode_number) = match view.kind.as_str() {
        "Movie" => (RatingMediaType::Movie, tmdb(view.tmdb_id.as_deref())?, None, None),
        "Series" => (RatingMediaType::Series, tmdb(view.tmdb_id.as_deref())?, None, None),
        "Episode" => (
            RatingMediaType::Episode,
            tmdb(series_tmdb)?,
            Some(view.season_number?),
            Some(view.episode_number?),
        ),
        _ => return None,
    };
    Some(PersonalIdentity {
        media_type,
        tmdb_id,
        season_number,
        episode_number,
    })
}

impl MediaPage {
    /// L'identité de notation de la fiche (`rating_identity`), la série d'un épisode connue ou non.
    pub(crate) fn identity(&self, view: &FicheView) -> Option<PersonalIdentity> {
        let series_tmdb = self.actions.series_tmdb.get().cloned().flatten();
        rating_identity(view, series_tmdb.as_deref())
    }

    /// Les demandes annexes de la rangée d'actions, UNE fois par titre — la note dès que la fonction
    /// est là (le serveur peut la déclarer après l'arrivée de la fiche).
    pub(crate) fn ensure_actions(&mut self, view: &FicheView, cx: &mut Context<Self>) {
        // Hors ligne : seule la pilule de lecture d'une série se demande (le moteur répond du disque).
        let offline = state::offline(cx);
        if self.actions.score_for.as_deref() != Some(view.id.as_str())
            && !offline
            && state::capability(cx, "library.personalRating")
            && let Some(identity) = self.identity(view)
        {
            self.actions.score_for = Some(view.id.clone());
            self.actions.score = Resource::remembered(
                cx,
                QueryKey::new("detail.score", &view.id),
                |page| &mut page.actions.score,
                move |client| ask::my_score(client, identity),
            );
        }
        if self.actions.asked_for.as_deref() == Some(view.id.as_str()) {
            return;
        }
        self.actions.asked_for = Some(view.id.clone());
        if view.kind == "Episode"
            && !offline
            && let Some(series_id) = view.series_id.clone()
        {
            self.actions.series_tmdb = Resource::cached(
                cx,
                QueryKey::new("detail.seriesTmdb", &series_id),
                super::STEADY,
                |page| &mut page.actions.series_tmdb,
                move |client| async move { Ok(ask::fiche_view(client, series_id).await?.tmdb_id) },
            );
        }
        if view.kind == "Series" {
            let series_id = view.id.clone();
            self.actions.series = Resource::remembered(
                cx,
                QueryKey::new("detail.seriesPlay", &series_id),
                |page| &mut page.actions.series,
                move |client| ask::series_play(client, series_id),
            );
        }
        if offline {
            return;
        }
        let (item_id, lang) = (view.id.clone(), i18n::current_lang().code().to_owned());
        self.actions.trailers = Resource::cached(
            cx,
            QueryKey::new("detail.trailers", &(&item_id, &lang)),
            super::STEADY,
            |page| &mut page.actions.trailers,
            move |client| ask::fiche_trailers(client, item_id, lang),
        );
    }

    /// Une bascule de la capsule : vue tout de suite, puis dite au moteur ; un refus la défait.
    pub(crate) fn toggle(&mut self, toggle: UserDataToggle, cx: &mut Context<Self>) {
        let Some(mut view) = self.view.get().cloned() else {
            return;
        };
        let flag = match toggle {
            UserDataToggle::Favorite => &mut view.user_data.favorite,
            UserDataToggle::Played => &mut view.user_data.played,
            UserDataToggle::Watchlist => &mut view.user_data.watchlist,
        };
        *flag = !*flag;
        let (on, item_id) = (*flag, view.id.clone());
        self.view.set(view);
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let _ = ask::set_user_data(client, toggle, item_id, on).await;
            // Accepté ou refusé, la fiche se relit : elle dit ce que le serveur sait (reprise comprise).
            let _ = page.update(cx, |page, cx| {
                engine::invalidate(cx, &page.view_key());
                page.reload(cx);
            });
        })
        .detach();
    }

    /// La note posée (1 à 10) ; la MÊME valeur recliquée la retire (`StarRating.pick`).
    pub(crate) fn rate(&mut self, picked: u8, cx: &mut Context<Self>) {
        let Some(view) = self.view.get() else {
            return;
        };
        let Some(identity) = self.identity(view) else {
            return;
        };
        let previous = self.actions.score.get().copied().flatten();
        let current = previous.map(|score| score.round() as u8);
        let next = (current != Some(picked)).then_some(f64::from(picked));
        self.actions.score.set(next);
        cx.notify();
        let (client, item_id) = (engine::client(cx), view.id.clone());
        cx.spawn(async move |page, cx| {
            if ask::rate(client, identity, next, item_id).await.is_err() {
                let _ = page.update(cx, |page, cx| {
                    page.actions.score.set(previous);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    pub(crate) fn hover_score(&mut self, score: Option<u8>, cx: &mut Context<Self>) {
        if self.actions.hover_score != score {
            self.actions.hover_score = score;
            cx.notify();
        }
    }
}
