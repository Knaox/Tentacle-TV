//! « GARDER HORS LIGNE » sur la fiche (`DetailDownloadAction`, variante capsule ; `DownloadGlyph`,
//! `ui/QueueRing.tsx`) : un film ou un épisode. Pas encore gardé : la flèche, et le clic ouvre la
//! feuille — elle vit dans la zone du hors ligne (`tentacle-gpui-offline`), ouverte par son action
//! NOMMÉE (`offline::KeepOffline`, données en JSON) : aucune dépendance entre zones. En cours : la
//! flèche pleine et l'anneau d'avancement ; gardé : la flèche pleine en vert. Dans ces deux cas le
//! clic mène aux transferts (`/downloads`). Sur une série : « Télécharger la série » (ses saisons à cocher),
//! « en cours » dès qu'un de ses épisodes l'est — l'anneau reste à vide, jamais « gardée » en vert.
use gpui::{App, Bounds, Context, Div, Pixels, Stateful, Subscription, Window, canvas, point, prelude::*, px};
use tentacle_client::{
    Client, DeviceItemState, Event, FicheView, OfflineAnswer, OfflineEngineAnswer, OfflineEngineIntent, OfflineEvent,
    OfflineIntent, OfflineListEntry, OfflineStatus, Refused,
};
use tentacle_gpui_kit::components::tip;
use tentacle_gpui_kit::engine::{self, Resource};
use tentacle_gpui_kit::session;
use tentacle_gpui_kit::theme::{self, ThemeMode};
use tentacle_gpui_kit::{Icon, i18n, route};

use super::MediaPage;
use super::actions::inked_capsule_button;
use super::title::secondary;

/// `STROKE` de l'anneau, et sa marge dans le bouton (`inset-[2px]`).
const RING_STROKE: f32 = 2.5;
const RING_INSET: f32 = 2.0;

/// Ce que l'appareil garde de ce titre ; `None` : rien (ou le moteur hors ligne n'est pas ouvert).
async fn state_for(client: Client, item_id: String) -> Result<Option<OfflineListEntry>, Refused> {
    let intent = OfflineEngineIntent::StateForItem { item_id };
    match client.ask(OfflineIntent::Engine(Box::new(intent))).await {
        Ok(OfflineAnswer::Engine(answer)) => match *answer {
            OfflineEngineAnswer::StateForItem(entry) => Ok(entry.map(|entry| *entry)),
            _ => Ok(None),
        },
        _ => Ok(None),
    }
}

/// Une série : le premier de ses épisodes en route (`seriesActive`), d'après la liste de l'appareil.
async fn active_episode(client: Client, series_id: String) -> Result<Option<OfflineListEntry>, Refused> {
    let entries = match client
        .ask(OfflineIntent::Engine(Box::new(OfflineEngineIntent::List)))
        .await
    {
        Ok(OfflineAnswer::Engine(answer)) => match *answer {
            OfflineEngineAnswer::List(entries) => entries,
            _ => Vec::new(),
        },
        _ => Vec::new(),
    };
    Ok(entries
        .into_iter()
        .find(|entry| entry.series_id.as_deref() == Some(series_id.as_str()) && is_active(entry.file.status)))
}

/// La session voit-elle le hors ligne (`sees` du moteur : le compte de l'APPAREIL, jamais un
/// profil) ? `None` : le moteur n'est pas ouvert — la séance du kit décide seule.
async fn engine_sees(client: Client) -> Option<bool> {
    match client
        .ask(OfflineIntent::Engine(Box::new(OfflineEngineIntent::EngineStatus)))
        .await
    {
        Ok(OfflineAnswer::Engine(answer)) => match *answer {
            OfflineEngineAnswer::EngineStatus(status) => Some(status.sees),
            _ => None,
        },
        _ => None,
    }
}

/// En route vers l'appareil (en file, en transfert, en pause, en échec) : la règle du moteur (K-3).
fn is_active(status: OfflineStatus) -> bool {
    matches!(
        DeviceItemState::of_status(status),
        Some(DeviceItemState::Active | DeviceItemState::Error)
    )
}

/// L'état gardé de la fiche, suivi en direct (`downloads://changed`, `downloads://progress`).
pub struct KeptState {
    asked_for: Option<String>,
    pub entry: Resource<Option<OfflineListEntry>>,
    /// Une série : `entry` est l'un de ses épisodes en route.
    series: bool,
    /// Ce que le moteur dit de la session (`engine_sees`) ; `None` : pas encore su, ou moteur fermé.
    sees: Option<bool>,
    _events: Option<Subscription>,
}

impl Default for KeptState {
    fn default() -> Self {
        Self {
            asked_for: None,
            entry: Resource::idle(),
            series: false,
            sees: None,
            _events: None,
        }
    }
}

impl MediaPage {
    /// D-34 : la fiche montre-t-elle QUOI QUE CE SOIT du hors ligne ? Le droit de la session, pas
    /// une séance de profil (celle du kit, et celle que le moteur relit dans le stockage de l'app :
    /// `offlineOwnerOf` — le hors ligne appartient au compte de l'appareil).
    pub(crate) fn offline_shown(&self, cx: &App) -> bool {
        super::state::capability(cx, "offline.keep")
            && session::profile_session(cx).is_none()
            && self.kept.sees != Some(false)
    }

    pub(crate) fn ensure_kept(&mut self, view: &FicheView, cx: &mut Context<Self>) {
        let series = view.kind == "Series";
        if !(keeps_single(view) || series) || self.kept.asked_for.as_deref() == Some(view.id.as_str()) {
            return;
        }
        self.kept.asked_for = Some(view.id.clone());
        self.kept.series = series;
        self.reload_sees(cx);
        self.reload_kept(cx);
        self.kept._events = Some(engine::on_event(cx, |page, event, cx| match event {
            Event::Offline(OfflineEvent::Changed) => {
                page.reload_kept(cx);
                page.reload_sees(cx);
            }
            Event::Offline(OfflineEvent::Progress {
                file_id,
                bytes_done,
                expected_size,
            }) => {
                let Some(Some(mut entry)) = page.kept.entry.get().cloned() else {
                    return;
                };
                if entry.file.id == *file_id {
                    entry.file.bytes_done = *bytes_done;
                    entry.file.expected_size = expected_size.or(entry.file.expected_size);
                    page.kept.entry.set(Some(entry));
                    cx.notify();
                }
            }
            _ => {}
        }));
    }

    fn reload_sees(&mut self, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        cx.spawn(async move |page, cx| {
            let sees = engine_sees(client).await;
            let _ = page.update(cx, |page, cx| {
                if page.kept.sees != sees {
                    page.kept.sees = sees;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    fn reload_kept(&mut self, cx: &mut Context<Self>) {
        let Some(item_id) = self.kept.asked_for.clone() else {
            return;
        };
        let series = self.kept.series;
        self.kept.entry.reload(
            cx,
            |page| &mut page.kept.entry,
            move |client| async move {
                if series {
                    active_episode(client, item_id).await
                } else {
                    state_for(client, item_id).await
                }
            },
        );
    }
}

/// Un titre que la feuille sait prendre seul : un film, un épisode.
fn keeps_single(view: &FicheView) -> bool {
    matches!(view.kind.as_str(), "Movie" | "Episode")
}

/// Les données de l'action : le titre, son sujet (« Série — Épisode »).
fn data(view: &FicheView) -> serde_json::Value {
    if view.kind == "Series" {
        // `mode="series"` : ses saisons à cocher.
        return serde_json::json!({ "item_id": view.id, "title": view.name, "series": true, "series_id": view.id });
    }
    let episode = view.kind == "Episode";
    let title = match (&view.series_name, episode) {
        (Some(series), true) => format!("{series} — {}", view.name),
        _ => view.name.clone(),
    };
    // Un épisode dit sa série et sa saison : la feuille propose le périmètre (`ScopeChoice`).
    serde_json::json!({
        "item_id": view.id, "title": title, "episode": episode,
        "series_id": view.series_id, "season_id": view.season_id,
        "season_number": view.season_number, "series_name": view.series_name,
    })
}

/// L'anneau d'avancement (`QueueRing`) : la piste, puis l'arc au dégradé de la jauge depuis midi.
fn ring(ratio: f32) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, _, window: &mut Window, _: &mut App| {
            let p = theme::palette_of(ThemeMode::Dark);
            let center = bounds.center();
            let radius = f32::from(bounds.size.width.min(bounds.size.height)) / 2.0 - RING_STROKE / 2.0;
            let arc = |turn: f32| {
                let steps = ((turn * 72.0).ceil() as usize).max(2);
                (0..=steps)
                    .map(|k| {
                        let angle =
                            std::f32::consts::TAU * turn * k as f32 / steps as f32 - std::f32::consts::FRAC_PI_2;
                        point(center.x + px(radius * angle.cos()), center.y + px(radius * angle.sin()))
                    })
                    .collect::<Vec<_>>()
            };
            let mut track = gpui::PathBuilder::stroke(px(RING_STROKE));
            track.add_polygon(&arc(1.0), true);
            if let Ok(path) = track.build() {
                window.paint_path(path, p.gauge_track);
            }
            if ratio > 0.0 {
                let mut paint = gpui::PathBuilder::stroke(px(RING_STROKE));
                paint.add_polygon(&arc(ratio.min(1.0)), false);
                if let Ok(path) = paint.build() {
                    window.paint_path(path, theme::gauge_gradient());
                }
            }
        },
    )
    .absolute()
    .inset(px(RING_INSET))
}

/// Hors ligne (I-9) : la pastille d'un film ou d'un épisode GARDÉ en entier seulement (son clic mène aux
/// transferts) — garder une série, une saison ou un titre absent exige le serveur.
pub fn offline_button(page: &MediaPage, view: &FicheView, cx: &App) -> Option<Stateful<Div>> {
    let entry = page.kept.entry.get().cloned().flatten()?;
    let complete = view.kind != "Series" && entry.file.status == OfflineStatus::Complete;
    button(page, view).filter(|_| complete && page.offline_shown(cx))
}

/// Le bouton de la capsule (44, `icon-btn`), s'il a un sens pour ce titre.
pub fn button(page: &MediaPage, view: &FicheView) -> Option<Stateful<Div>> {
    let series = view.kind == "Series";
    if !keeps_single(view) && !series {
        return None;
    }
    let entry = page.kept.entry.get().cloned().flatten();
    let status = entry.as_ref().map(|entry| entry.file.status);
    let complete = !series && status == Some(OfflineStatus::Complete);
    let active = status.is_some_and(is_active);
    let label = i18n::tr(if complete {
        "downloads:downloadedBadge"
    } else if active {
        "downloads:statusDownloading"
    } else if series {
        "downloads:seriesDownload"
    } else {
        "downloads:download"
    });
    let glyph = if complete || active {
        Icon::DownloadSimpleFill
    } else {
        Icon::DownloadSimple
    };
    // Une série : ses épisodes sont plusieurs, l'anneau reste à vide.
    let ratio = entry
        .as_ref()
        .filter(|_| !series)
        .and_then(|entry| {
            let total = entry.file.expected_size.filter(|total| *total > 0)?;
            Some(entry.file.bytes_done as f32 / total as f32)
        })
        .unwrap_or(0.0);
    let data = data(view);
    // Gardé : `--media-badge-success-fg`, le vert du sombre — sur l'image comme en clair.
    let ink = if complete {
        theme::palette_of(ThemeMode::Dark).status_success_fg
    } else {
        secondary()
    };
    Some(
        inked_capsule_button("detail.offline", glyph, ink, !complete, 44.0)
            .tooltip(tip(label))
            .when(active, |button| button.child(ring(ratio)))
            .on_click(move |_, _, cx| {
                if complete || active {
                    route::navigate("/downloads", cx);
                } else if let Ok(action) = cx.build_action("offline::KeepOffline", Some(data.clone())) {
                    cx.defer(move |cx| cx.dispatch_action(action.as_ref()));
                }
            }),
    )
}
