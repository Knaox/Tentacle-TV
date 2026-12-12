//! LA FEUILLE EN MODE SAISON (`DownloadDialog.tsx`, `mode="season"`, `useDownloadDialogState`) : la
//! liste des épisodes à cocher (`checklist.rs`), la taille et le nombre de ce qui est coché, et l'envoi
//! des seuls épisodes cochés — un à un dans la file du moteur.
use std::collections::{HashMap, HashSet};

use gpui::{Context, Subscription};
use tentacle_client::{Event, OfflineEvent};
use tentacle_gpui_kit::engine::{self, Resource};

use super::ask::{self, Choices};
use super::checklist::{self, Episodes};
use super::sheet::KeepSheet;

pub struct SeasonPick {
    pub episodes: Resource<Episodes>,
    pub unchecked: HashSet<String>,
    pub sizes: HashMap<String, i64>,
    /// La variante dont les tailles ont été demandées (`Some(light)`).
    sized_for: Option<(bool, Option<String>)>,
    /// Une série entière : les lignes sont ses saisons (`SeasonChecklist`).
    pub seasons: bool,
    /// La sélection faite sur la fiche (« Garder la sélection hors ligne ») : seuls ces épisodes
    /// partent cochés, une fois la liste lue.
    pub only: Option<HashSet<String>>,
    /// Les cases de départ sont posées (une fois la liste lue : `Episodes::first_unchecked`).
    primed: bool,
    /// La liste de l'appareil change (un épisode mis en file, fini, retiré) : les lignes prises se
    /// verrouillent feuille ouverte — un épisode refusé faute de place laissait les autres cochables.
    _device: Subscription,
}

impl SeasonPick {
    /// `season_id` : les épisodes de cette saison ; `None` : les saisons de la série.
    pub fn new(series_id: String, season_id: Option<String>, cx: &mut Context<KeepSheet>) -> Self {
        let seasons = season_id.is_none();
        Self {
            seasons,
            episodes: Resource::load(cx, field, move |client| {
                checklist::episodes(client, series_id, season_id)
            }),
            unchecked: HashSet::new(),
            sizes: HashMap::new(),
            sized_for: None,
            only: None,
            primed: false,
            _device: engine::on_event(cx, |sheet: &mut KeepSheet, event, cx| {
                if matches!(event, Event::Offline(OfflineEvent::Changed)) {
                    reload_device(sheet, cx);
                }
            }),
        }
    }

    /// Les épisodes cochés qui ne sont pas déjà sur l'appareil.
    pub fn selected(&self) -> Vec<String> {
        let Some(episodes) = self.episodes.get() else {
            return Vec::new();
        };
        episodes
            .cards
            .iter()
            .filter(|card| !episodes.locked(card, self.seasons) && !self.unchecked.contains(&card.id))
            .map(|card| card.id.clone())
            .collect()
    }

    /// Le nombre d'épisodes coché (une saison compte ses épisodes).
    pub fn episode_count(&self) -> i64 {
        let Some(episodes) = self.episodes.get() else {
            return 0;
        };
        let selected = self.selected();
        if !self.seasons {
            return selected.len() as i64;
        }
        episodes
            .cards
            .iter()
            .filter(|card| selected.contains(&card.id))
            .map(|card| episodes.season_left(card).unwrap_or(0) as i64)
            .sum()
    }

    /// La taille de ce qui est coché ; `None` tant qu'une taille manque.
    pub fn total(&self) -> Option<i64> {
        self.selected().iter().map(|id| self.sizes.get(id).copied()).sum()
    }
}

fn field(sheet: &mut KeepSheet) -> &mut Resource<Episodes> {
    &mut sheet.pick.as_mut().expect("le mode saison").episodes
}

/// Relit ce que l'appareil garde ; les épisodes, eux, ne changent pas.
fn reload_device(sheet: &mut KeepSheet, cx: &mut Context<KeepSheet>) {
    if sheet.pick.is_none() {
        return;
    }
    let client = engine::client(cx);
    cx.spawn(async move |sheet, cx| {
        let device = checklist::device(client).await;
        sheet
            .update(cx, |sheet, cx| {
                let Some(pick) = sheet.pick.as_mut() else { return };
                let Some(mut episodes) = pick.episodes.get().cloned() else {
                    return;
                };
                episodes.device = device;
                pick.episodes.set(episodes);
                cx.notify();
            })
            .ok();
    })
    .detach();
}

impl KeepSheet {
    /// Les tailles des épisodes, redemandées quand la variante change (au rendu).
    pub(super) fn ensure_sizes(&mut self, cx: &mut Context<Self>) {
        let wanted = (self.choices().light, self.choices().preset.clone());
        let choices: Choices = self.choices().clone();
        let Some(pick) = self.pick.as_mut() else {
            return;
        };
        let Some(episodes) = pick.episodes.get() else {
            return;
        };
        // Les cases de départ, posées une fois : la sélection de la fiche, sinon le déjà-vu décoché.
        if !pick.primed {
            pick.primed = true;
            pick.unchecked = episodes.first_unchecked(pick.only.take().as_ref());
        }
        let Some(episodes) = pick.episodes.get() else {
            return;
        };
        if pick.sized_for.as_ref() == Some(&wanted) {
            return;
        }
        pick.sized_for = Some(wanted);
        let ids: Vec<String> = episodes.cards.iter().map(|card| card.id.clone()).collect();
        let lang = tentacle_gpui_kit::i18n::current_lang().code().to_owned();
        let client = engine::client(cx);
        cx.spawn(async move |sheet, cx| {
            let sizes = checklist::sizes(client, ids, choices, lang).await;
            sheet
                .update(cx, |sheet, cx| {
                    if let Some(pick) = sheet.pick.as_mut() {
                        pick.sizes = sizes;
                    }
                    cx.notify();
                })
                .ok();
        })
        .detach();
    }

    pub(super) fn toggle_episode(&mut self, id: &str, cx: &mut Context<Self>) {
        if let Some(pick) = self.pick.as_mut()
            && !pick.unchecked.remove(id)
        {
            pick.unchecked.insert(id.to_owned());
        }
        cx.notify();
    }
}

/// Met en file chaque épisode coché ; rend (acceptés, premier refus faute de place écrit).
pub async fn keep_each(
    client: tentacle_client::Client,
    ids: Vec<String>,
    choices: Choices,
    free: i64,
    lang: String,
) -> (usize, Option<(String, String)>) {
    let mut accepted = 0;
    let mut refused = None;
    for id in ids {
        match ask::keep(client.clone(), id, choices.clone(), free, lang.clone()).await {
            Ok(kept) if kept.outcome.accepted => accepted += kept.outcome.file_ids.len().max(1),
            Ok(kept) => {
                refused.get_or_insert((kept.needed_text, kept.free_text));
            }
            Err(_) => {}
        }
    }
    (accepted, refused)
}
