//! L'ÉTAT de la section « Saisons & Épisodes » : les saisons de la série, la saison ouverte, ses
//! épisodes — et les gestes « vu » (un épisode, une saison entière), dits au moteur puis relus.
use gpui::{Context, FocusHandle};
use tentacle_client::{FicheCard, FicheRow, FicheView, UserDataToggle};
use tentacle_gpui_kit::engine::{self, QueryKey, Resource};

use super::MediaPage;
use crate::ask;

pub struct SeasonsState {
    /// La série dont les saisons ont été demandées.
    asked_for: Option<String>,
    pub seasons: Resource<Vec<FicheCard>>,
    /// La saison choisie à la main (sinon celle que le moteur ouvre d'office).
    picked: Option<String>,
    /// La saison dont les épisodes sont demandés.
    episodes_for: Option<String>,
    pub episodes: Resource<Vec<FicheCard>>,
    pub strip: super::strip::Strip,
    /// La bande des rubans, et la saison où elle s'est déjà placée sur l'épisode en cours.
    pub ribbons: super::strip::Strip,
    pub centered_for: Option<String>,
    /// Où commence la liste des épisodes dans la page.
    pub list_top: super::episode_list::ListTop,
    /// La saison visée au clavier (cerclée), avant d'être ouverte.
    pub cursor: Option<usize>,
    /// Le focus de la bande (Tab y entre).
    pub focus: Option<FocusHandle>,
    /// La sélection d'épisodes (« Sélectionner », REC-44) ; `None` : hors du mode sélection.
    pub selection: Option<std::collections::BTreeSet<String>>,
    /// Le pointeur est sur la section : la saison ouverte TIENT (H-30, rien ne bouge sous le curseur).
    held: bool,
    /// Les épisodes de la série gardés sur l'appareil (J-6).
    pub device: super::device::DeviceEpisodes,
}

impl Default for SeasonsState {
    fn default() -> Self {
        Self {
            asked_for: None,
            seasons: Resource::idle(),
            picked: None,
            episodes_for: None,
            episodes: Resource::idle(),
            strip: Default::default(),
            ribbons: Default::default(),
            centered_for: None,
            list_top: Default::default(),
            cursor: None,
            focus: None,
            selection: None,
            held: false,
            device: Default::default(),
        }
    }
}

/// La série dont la fiche montre les saisons : elle-même, ou celle de l'épisode.
pub fn series_of(view: &FicheView) -> Option<String> {
    match view.kind.as_str() {
        "Series" => Some(view.id.clone()),
        "Episode" => view.series_id.clone(),
        _ => None,
    }
}

impl SeasonsState {
    /// La saison dont les épisodes sont montrés.
    pub(crate) fn open_season_id(&self) -> Option<&str> {
        self.episodes_for.as_deref()
    }
}

impl MediaPage {
    /// La saison dont les épisodes sont montrés.
    pub(crate) fn open_season_card(&self) -> Option<&FicheCard> {
        let id = self.seasons.open_season_id()?;
        self.seasons.seasons.get()?.iter().find(|season| season.id == id)
    }

    /// La saison ouverte : celle choisie, celle de l'adresse (`?season=`), celle de l'épisode
    /// ouvert, celle que le moteur désigne (`seasonSelection`), sinon la première.
    pub(crate) fn open_season(&self, view: &FicheView) -> Option<String> {
        let seasons = self.seasons.seasons.get()?;
        let known = |id: &String| seasons.iter().any(|season| &season.id == id);
        self.seasons
            .picked
            .clone()
            .filter(known)
            // Sous le pointeur, la saison ouverte tient : « vu » sur le dernier épisode ne fait pas sauter
            // la section à la saison suivante ; elle s'y range au lâcher (`heldRowView`, H-30).
            .or_else(|| {
                self.seasons
                    .episodes_for
                    .clone()
                    .filter(|_| self.seasons.held)
                    .filter(known)
            })
            .or_else(|| self.open_season.clone().filter(known))
            .or_else(|| view.season_id.clone().filter(|_| view.kind == "Episode").filter(known))
            .or_else(|| {
                seasons
                    .iter()
                    .find(|season| season.selected)
                    .map(|season| season.id.clone())
            })
            .or_else(|| seasons.first().map(|season| season.id.clone()))
    }

    /// Les demandes de la section, à chaque rendu : les saisons une fois, les épisodes à chaque
    /// changement de saison ouverte.
    pub(crate) fn ensure_seasons(&mut self, view: &FicheView, cx: &mut Context<Self>) {
        let Some(series_id) = series_of(view) else {
            return;
        };
        if self.seasons.focus.is_none() {
            self.seasons.focus = Some(cx.focus_handle().tab_stop(true));
        }
        self.ensure_device(&series_id, cx);
        if self.seasons.asked_for.as_deref() != Some(series_id.as_str()) {
            self.seasons.asked_for = Some(series_id.clone());
            let wanted = series_id.clone();
            self.seasons.seasons = Resource::remembered(
                cx,
                QueryKey::new("detail.seasons", &wanted),
                |page| &mut page.seasons.seasons,
                move |client| ask::fiche_row(client, FicheRow::Seasons { series_id: wanted }),
            );
        }
        let open = self.open_season(view);
        if open.is_some() && open != self.seasons.episodes_for {
            self.seasons.episodes_for = open.clone();
            self.load_episodes(series_id, open.unwrap_or_default(), false, cx);
        }
    }

    fn load_episodes(&mut self, series_id: String, season_id: String, keep: bool, cx: &mut Context<Self>) {
        let key = QueryKey::new("detail.episodes", &(&series_id, &season_id));
        let row = FicheRow::Episodes { series_id, season_id };
        if keep {
            self.seasons.episodes.reload(
                cx,
                |page| &mut page.seasons.episodes,
                move |client| ask::fiche_row(client, row),
            );
        } else {
            self.seasons.episodes = Resource::remembered(
                cx,
                key,
                |page| &mut page.seasons.episodes,
                move |client| ask::fiche_row(client, row),
            );
        }
    }

    /// Le pointeur entre dans la section ou en sort : au lâcher, la saison ouverte suit à nouveau le moteur.
    pub(crate) fn hold_seasons(&mut self, held: bool, cx: &mut Context<Self>) {
        if self.seasons.held != held {
            self.seasons.held = held;
            cx.notify();
        }
    }

    pub(crate) fn pick_season(&mut self, season_id: String, cx: &mut Context<Self>) {
        self.seasons.picked = Some(season_id);
        self.seasons.cursor = None;
        // Une autre saison : la sélection se referme (`exitSelectionMode`).
        self.seasons.selection = None;
        cx.notify();
    }

    /// « Vu » d'un épisode ou d'une saison entière : dit au moteur, puis la section se relit
    /// (épisodes, pastilles, et ce que « Lecture » vise).
    pub(crate) fn set_played(&mut self, item_id: String, on: bool, cx: &mut Context<Self>) {
        // Tout de suite sur la ligne : la coche répond au clic.
        if let Some(mut episodes) = self.seasons.episodes.get().cloned() {
            for episode in episodes.iter_mut().filter(|episode| episode.id == item_id) {
                episode.watched = on;
                episode.progress_percent = 0.0;
            }
            self.seasons.episodes.set(episodes);
            cx.notify();
        }
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let _ = ask::set_user_data(client, UserDataToggle::Played, item_id, on).await;
            let _ = page.update(cx, |page, cx| page.refresh_series(cx));
        })
        .detach();
    }

    pub(crate) fn refresh_series(&mut self, cx: &mut Context<Self>) {
        let Some(series_id) = self.seasons.asked_for.clone() else {
            return;
        };
        let wanted = series_id.clone();
        self.seasons.seasons.reload(
            cx,
            |page| &mut page.seasons.seasons,
            move |client| ask::fiche_row(client, FicheRow::Seasons { series_id: wanted }),
        );
        if let Some(season_id) = self.seasons.episodes_for.clone() {
            self.load_episodes(series_id.clone(), season_id, true, cx);
        }
        self.actions.series.reload(
            cx,
            |page| &mut page.actions.series,
            move |client| ask::series_play(client, series_id),
        );
        engine::invalidate(cx, &self.view_key());
        self.reload(cx);
    }
}
