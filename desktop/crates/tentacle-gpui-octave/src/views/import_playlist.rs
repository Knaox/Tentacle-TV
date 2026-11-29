//! IMPORTER une playlist — `import/ImportPlaylistHost.tsx`, mode « Lien ou liste » (`ImportForm`, `ImportProgress`,
//! `ImportResult`) : un champ (un lien de playlist ou d'album, ou une liste collée), ce qu'Octave en a compris sous le
//! champ, puis l'import suivi jusqu'à son bilan. Tout se décide au moteur (`octave.import` : `pasted`, `start`, `job`,
//! qui dit quand resonder) ; ici, l'état de la boîte. Le rendu : `import_playlist_view.rs`. « Un album » :
//! `import_album.rs` (le remplissage : `data/import_into.rs`) ; « Fichiers » attend l'extension qui importe des
//! fichiers. Ouverte depuis une playlist (« Importer dans « … » »), la boîte n'offre que l'album.

use std::time::Duration;

use gpui::{App, AppContext, Context, Entity, Subscription, Window};
use serde_json::{Value, json};
use tentacle_gpui_kit::components::{self, InputEvent, InputState, TextAreaState, modal};
use tentacle_gpui_kit::{engine, session, t};

use crate::data::models::Album;
use crate::data::{door, playlist_add};

pub struct ImportPlaylist {
    pub(super) input: Entity<TextAreaState>,
    /// Ce qu'Octave a compris du collé (`PastedImport`).
    pub(super) pasted: Value,
    /// L'état de l'import lancé (`ImportView`) ; `None` : le formulaire.
    pub(super) view: Option<Value>,
    pub(super) starting: bool,
    /// « Voir lesquels et pourquoi » ouvert.
    pub(super) report_open: bool,
    /// Le numéro du suivi en cours : un suivi d'avant (boîte refermée, autre import) s'arrête.
    serial: u64,
    /// La voie choisie (« link », « album ») ; une voie qui n'est pas offerte cède à la première qui l'est.
    pub(super) mode: &'static str,
    /// Ouverte depuis une playlist : son identifiant et son nom.
    pub(super) target: Option<(String, String)>,
    pub(super) album_query: Entity<InputState>,
    pub(super) albums: Vec<Album>,
    pub(super) album_searching: bool,
    pub(super) album_serial: u64,
    pub(super) chosen: Option<Album>,
    _change: Subscription,
    _album_change: Subscription,
}

/// L'import est-il proposé (`music.playlistImport`) ? Rien sinon, aucune trace.
pub fn available(cx: &App) -> bool {
    session::features(cx).is_some_and(|view| {
        view.settled
            && view
                .features
                .iter()
                .any(|feature| feature.key == "octave.playlistImport" && feature.available)
    })
}

/// L'entrée du rail (`ImportEntryButton variant="rail"`) : 28, ronde, dans l'en-tête « Vos playlists ».
pub fn rail_entry(cx: &App) -> Option<gpui::AnyElement> {
    use gpui::prelude::*;
    if !available(cx) {
        return None;
    }
    let oc = crate::theme::palette();
    let p = oc.base;
    Some(
        gpui::div()
            .id("octave-rail-import")
            .group("octave-rail-import")
            .flex()
            .size_7()
            .items_center()
            .justify_center()
            .rounded_full()
            .cursor_pointer()
            .hover(move |style| style.bg(oc.hover))
            .tooltip(tentacle_gpui_kit::components::tip(t!("musicImport:entry")))
            .child(
                tentacle_gpui_kit::icons::icon(
                    tentacle_gpui_kit::icons::Icon::ArrowSquareIn,
                    gpui::px(16.0),
                    p.text_tertiary,
                )
                .group_hover("octave-rail-import", move |style| style.text_color(p.text_primary)),
            )
            .on_click(|_, _, cx| open(cx))
            .into_any_element(),
    )
}

pub fn open(cx: &mut App) {
    open_with(None, cx);
}

/// « Importer dans « … » » (`ImportIntoButton`) : un album entre à la fin de cette playlist.
pub fn open_into(playlist_id: String, name: String, cx: &mut App) {
    open_with(Some((playlist_id, name)), cx);
}

fn open_with(target: Option<(String, String)>, cx: &mut App) {
    crate::data::import_into::reset(cx);
    modal::open(cx, 560.0, move |window, cx| {
        let target = target.clone();
        cx.new(|cx| {
            let mut view = ImportPlaylist::new(target, window, cx);
            view.search_albums(cx);
            view
        })
        .into()
    });
}

async fn ask(client: &tentacle_client::Client, mut intent: Value) -> Option<Value> {
    intent["type"] = json!("import");
    door::ask(client, intent).await.ok()
}

impl ImportPlaylist {
    fn new(target: Option<(String, String)>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            TextAreaState::new(window, cx)
                .placeholder(t!("musicImport:placeholder"))
                .auto_grow(2, 6)
        });
        let change = cx.subscribe(&input, |view, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                view.classify(cx);
            }
        });
        // La fin d'un import d'album se montre dans une boîte ouverte, quelle qu'elle soit.
        crate::data::import_into::box_opened(cx);
        cx.on_release(|_, cx| crate::data::import_into::box_closed(cx)).detach();
        let album_query = cx.new(|cx| InputState::new(window, cx).placeholder(t!("musicImport:albumPlaceholder")));
        let album_change = cx.subscribe(&album_query, |view, _, event: &InputEvent, cx| {
            if matches!(event, InputEvent::Change) {
                view.search_albums(cx);
            }
        });
        Self {
            input,
            pasted: json!({ "kind": "empty" }),
            view: None,
            starting: false,
            report_open: false,
            serial: 0,
            mode: "link",
            target,
            album_query,
            albums: Vec::new(),
            album_searching: false,
            album_serial: 0,
            chosen: None,
            _change: change,
            _album_change: album_change,
        }
    }

    /// Les voies offertes : le lien (vers une playlist NEUVE seulement, et si le serveur sait importer), l'album.
    pub(super) fn modes(&self, cx: &App) -> Vec<&'static str> {
        let link = available(cx) && self.target.is_none();
        if link { vec!["link", "album"] } else { vec!["album"] }
    }

    pub(super) fn shown_mode(&self, cx: &App) -> &'static str {
        if self.modes(cx).contains(&self.mode) {
            self.mode
        } else {
            "album"
        }
    }

    /// Ce que le champ contient, compris par le moteur (`classifyPasted`).
    fn classify(&mut self, cx: &mut Context<Self>) {
        let raw = self.input.read(cx).value().to_string();
        let client = engine::client(cx);
        cx.spawn(async move |view, cx| {
            let told = ask(&client, json!({ "op": "pasted", "raw": raw })).await;
            view.update(cx, |view, cx| {
                if let Some(pasted) = told.and_then(|told| told.get("pasted").cloned()) {
                    view.pasted = pasted;
                    cx.notify();
                }
            })
            .ok();
        })
        .detach();
    }

    /// Ce qui partirait (`input` d'un lien lisible, ou d'une liste) ; `None` : rien à importer.
    pub(super) fn ready_input(&self) -> Option<Value> {
        let readable =
            self.pasted["kind"] == "text" || (self.pasted["kind"] == "url" && self.pasted["readable"] == true);
        readable.then(|| self.pasted["input"].clone())
    }

    pub(super) fn start(&mut self, cx: &mut Context<Self>) {
        let Some(input) = self.ready_input() else { return };
        self.starting = true;
        self.serial += 1;
        let serial = self.serial;
        let client = engine::client(cx);
        cx.spawn(async move |view, cx| {
            let told = ask(&client, json!({ "op": "start", "input": input })).await.unwrap_or(Value::Null);
            let job = told["jobId"].as_str().map(str::to_owned);
            let poll = told["pollMs"].as_u64();
            view.update(cx, |view, cx| {
                view.starting = false;
                view.view = Some(told.get("view").cloned().filter(|state| !state.is_null()).unwrap_or_else(
                    || json!({ "phase": if job.is_some() { "reading" } else { "failed" }, "failure": "failed", "fraction": 0 }),
                ));
                if let (Some(job), Some(poll)) = (job, poll) {
                    view.follow(job, poll, serial, cx);
                }
                cx.notify();
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    /// Resonde le travail au rythme que dit le moteur, jusqu'à la fin — boîte fermée comprise (« Continuer en
    /// arrière-plan » : l'import va au bout, et un avis le dit, « … importée »). Un autre import lancé de la même
    /// boîte arrête celui-ci.
    fn follow(&mut self, job: String, poll_ms: u64, serial: u64, cx: &mut Context<Self>) {
        let client = engine::client(cx);
        cx.spawn(async move |view, cx| {
            let (mut wait, mut misses) = (poll_ms, 0);
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(wait.max(250)))
                    .await;
                let Some(told) = ask(&client, json!({ "op": "job", "jobId": job })).await else {
                    misses += 1;
                    if misses > 30 {
                        break;
                    }
                    wait = 2_000;
                    continue;
                };
                misses = 0;
                let state = told.get("view").filter(|state| !state.is_null()).cloned();
                // La boîte : à jour si elle est encore là ; `Some(false)` : un autre import l'a remplacée.
                let shown = view
                    .update(cx, |view, cx| {
                        if view.serial != serial {
                            return false;
                        }
                        if let Some(state) = &state {
                            view.view = Some(state.clone());
                        }
                        cx.notify();
                        true
                    })
                    .ok();
                if shown == Some(false) {
                    break;
                }
                let phase = state
                    .as_ref()
                    .and_then(|state| state["phase"].as_str().map(str::to_owned));
                if phase.as_deref() == Some("done") {
                    let name = state
                        .as_ref()
                        .and_then(|state| state["report"]["name"].as_str().map(str::to_owned));
                    cx.update(|cx| {
                        playlist_add::notify_changed(cx);
                        if shown.is_none() {
                            components::toast::show(cx, t!("musicImport:toastDone", name = name.unwrap_or_default()));
                        }
                    });
                } else if phase.as_deref() == Some("failed") && shown.is_none() {
                    let failure = state
                        .as_ref()
                        .and_then(|state| state["failure"].as_str().map(str::to_owned));
                    cx.update(|cx| {
                        let key = format!("musicImport:failure.{}", failure.as_deref().unwrap_or("failed"));
                        components::toast::show(cx, t!(&key));
                    });
                }
                match told["pollMs"].as_u64() {
                    Some(next) => wait = next,
                    None => break,
                }
            }
        })
        .detach();
    }

    /// « Importer une autre playlist », « Réessayer » : le formulaire, vide ou tel qu'il était.
    pub(super) fn reset(&mut self, clear: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.serial += 1;
        self.view = None;
        self.report_open = false;
        if clear {
            self.input.update(cx, |input, cx| input.set_value("", window, cx));
            self.pasted = json!({ "kind": "empty" });
        }
        cx.notify();
    }
}
