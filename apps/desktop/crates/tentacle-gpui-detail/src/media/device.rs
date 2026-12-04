//! « SUR CET APPAREIL » dans la liste des épisodes (J-6 de la vague 4J) : quels épisodes de la série
//! l'appareil garde EN ENTIER (la liste du moteur, suivie en direct), et leur RETRAIT — un épisode
//! depuis sa ligne, ou toute une sélection depuis la barre — confirmé (Entrée retire, Échap annule :
//! `confirm_dialog` du kit, I-21). En ligne comme hors ligne : le moteur retire le fichier
//! (`Remove`), puis la section se relit — hors ligne, l'épisode retiré n'y est plus ; la dernière
//! copie retirée ramène aux titres de l'appareil (`/on-device`), la fiche n'ayant plus rien à servir.
use std::collections::{BTreeMap, BTreeSet};

use gpui::{Context, Subscription};
use tentacle_client::{
    Client, DeviceIndex, DeviceItemState, Event, OfflineAnswer, OfflineEngineAnswer, OfflineEngineIntent, OfflineEvent,
    OfflineIntent, OfflineStatus, Refused,
};
use tentacle_gpui_kit::components::{ConfirmSpec, confirm_dialog, modal};
use tentacle_gpui_kit::engine::{self, Resource};
use tentacle_gpui_kit::{i18n, route, t};

use super::MediaPage;

/// Ce que l'appareil garde de la série (la règle du moteur, `DeviceIndex` : K-3) : les épisodes
/// COMPLETS (épisode → son fichier : la pastille, « Retirer de l'appareil »), et ceux EN ROUTE ou en
/// échec — eux aussi pris en charge : la ligne le dit, rien ne les regarde une seconde fois.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DeviceFiles {
    pub complete: BTreeMap<String, i64>,
    pub in_flight: BTreeSet<String>,
}

async fn kept_files(client: Client, series_id: String) -> Result<DeviceFiles, Refused> {
    let entries = match client
        .ask(OfflineIntent::Engine(Box::new(OfflineEngineIntent::List)))
        .await
    {
        Ok(OfflineAnswer::Engine(answer)) => match *answer {
            OfflineEngineAnswer::List(entries) => entries,
            _ => Vec::new(),
        },
        // Moteur fermé, profil : rien sur l'appareil pour cette session.
        _ => Vec::new(),
    };
    let entries: Vec<_> = entries
        .into_iter()
        .filter(|entry| entry.series_id.as_deref() == Some(series_id.as_str()))
        .collect();
    let index = DeviceIndex::of(&entries);
    let mut files = DeviceFiles::default();
    for entry in &entries {
        let id = &entry.file.item_id;
        match index.item_state(id) {
            Some(DeviceItemState::Complete) if entry.file.status == OfflineStatus::Complete => {
                files.complete.insert(id.clone(), entry.file.id);
            }
            Some(DeviceItemState::Active | DeviceItemState::Error) => {
                files.in_flight.insert(id.clone());
            }
            _ => {}
        }
    }
    Ok(files)
}

async fn remove(client: &Client, file_id: i64) {
    let intent = OfflineEngineIntent::Remove { file_id };
    let _ = client.ask(OfflineIntent::Engine(Box::new(intent))).await;
}

pub struct DeviceEpisodes {
    series: Option<String>,
    pub files: Resource<DeviceFiles>,
    _events: Option<Subscription>,
}

impl Default for DeviceEpisodes {
    fn default() -> Self {
        Self {
            series: None,
            files: Resource::idle(),
            _events: None,
        }
    }
}

impl MediaPage {
    /// Le fichier gardé d'un épisode, si l'appareil le garde en entier et que la fiche montre le hors
    /// ligne (jamais pendant un profil : le hors ligne appartient au compte de l'appareil).
    pub(crate) fn device_file(&self, episode_id: &str, cx: &gpui::App) -> Option<i64> {
        if !self.offline_shown(cx) {
            return None;
        }
        self.seasons.device.files.get()?.complete.get(episode_id).copied()
    }

    /// L'épisode est-il EN ROUTE vers l'appareil (en file, en transfert, en pause, en échec) ?
    pub(crate) fn device_in_flight(&self, episode_id: &str, cx: &gpui::App) -> bool {
        self.offline_shown(cx)
            && self
                .seasons
                .device
                .files
                .get()
                .is_some_and(|files| files.in_flight.contains(episode_id))
    }

    /// Un épisode se garde-t-il encore (ni complet, ni en route : `keep_offered` du moteur) ?
    pub(crate) fn device_keepable(&self, episode_id: &str, cx: &gpui::App) -> bool {
        self.device_file(episode_id, cx).is_none() && !self.device_in_flight(episode_id, cx)
    }

    /// La saison ouverte est-elle entièrement prise en charge ? Ce qu'en dit son bouton : « Sur cet
    /// appareil » (tout est complet) ou « Téléchargement » (une part est en route) ; `None` : il reste
    /// des épisodes à garder, ou la liste n'est pas lue.
    pub(crate) fn season_taken(&self, cx: &gpui::App) -> Option<&'static str> {
        let tentacle_gpui_kit::engine::Loadable::Ready(episodes) = self.seasons.episodes.state() else {
            return None;
        };
        if episodes.is_empty() || episodes.iter().any(|episode| self.device_keepable(&episode.id, cx)) {
            return None;
        }
        let all_complete = episodes
            .iter()
            .all(|episode| self.device_file(&episode.id, cx).is_some());
        Some(if all_complete {
            "cards:status.onDevice"
        } else {
            "downloads:statusDownloading"
        })
    }

    /// Les épisodes gardés de la série, demandés une fois, relus à chaque changement du hors ligne.
    pub(crate) fn ensure_device(&mut self, series_id: &str, cx: &mut Context<Self>) {
        if self.seasons.device.series.as_deref() == Some(series_id) {
            return;
        }
        self.seasons.device.series = Some(series_id.to_owned());
        self.reload_device(cx);
        self.seasons.device._events = Some(engine::on_event(cx, |page, event, cx| {
            if matches!(event, Event::Offline(OfflineEvent::Changed)) {
                page.reload_device(cx);
            }
        }));
    }

    fn reload_device(&mut self, cx: &mut Context<Self>) {
        let Some(series_id) = self.seasons.device.series.clone() else {
            return;
        };
        self.seasons.device.files.reload(
            cx,
            |page| &mut page.seasons.device.files,
            move |client| kept_files(client, series_id),
        );
    }

    /// Retire de l'appareil ces épisodes (`(épisode, fichier)`) après confirmation ; `name` : le titre
    /// d'un épisode seul, dit dans la confirmation.
    pub(crate) fn remove_from_device(
        &mut self,
        chosen: Vec<(String, i64)>,
        name: Option<String>,
        cx: &mut Context<Self>,
    ) {
        if chosen.is_empty() {
            return;
        }
        let spec = match (chosen.len(), name) {
            (1, Some(name)) => ConfirmSpec {
                title: i18n::tr("offline:removeConfirmTitle").into(),
                message: format!("{name}\n\n{}", i18n::tr("offline:removeConfirmMessage")).into(),
                confirm: i18n::tr("offline:remove").into(),
                cancel: i18n::tr("common:cancel").into(),
                danger: true,
            },
            (count, _) => ConfirmSpec {
                title: t!("offline:bulkRemoveConfirmTitle", count = count).into(),
                message: i18n::tr("offline:bulkRemoveConfirmMessage").into(),
                confirm: i18n::tr("offline:remove").into(),
                cancel: i18n::tr("common:cancel").into(),
                danger: true,
            },
        };
        let page = cx.weak_entity();
        confirm_dialog(cx, spec, move |dialog, _, cx| {
            dialog.update(cx, |dialog, cx| dialog.set_pending(true, cx)).ok();
            let (client, chosen, page) = (engine::client(cx), chosen.clone(), page.clone());
            cx.spawn(async move |cx| {
                for (_, file_id) in &chosen {
                    remove(&client, *file_id).await;
                }
                cx.update(|cx| {
                    modal::close(cx);
                    page.update(cx, |page, cx| page.removed_from_device(&chosen, cx)).ok();
                });
            })
            .detach();
        });
    }

    /// Après un retrait : la sélection se referme, la section se relit ; hors ligne, plus rien de
    /// gardé dans la série ramène aux titres de l'appareil.
    fn removed_from_device(&mut self, chosen: &[(String, i64)], cx: &mut Context<Self>) {
        self.seasons.selection = None;
        let left = self.seasons.device.files.get().is_some_and(|files| {
            files
                .complete
                .keys()
                .any(|id| !chosen.iter().any(|(gone, _)| gone == id))
        });
        if super::state::offline(cx) && !left {
            route::navigate("/on-device", cx);
            return;
        }
        self.reload_device(cx);
        self.refresh_series(cx);
    }
}
