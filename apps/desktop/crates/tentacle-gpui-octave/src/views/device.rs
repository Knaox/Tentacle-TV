//! « Sur cet appareil » — `offline/DeviceView.tsx` (`/octave/device`) : la musique que le compte de
//! l'appareil a gardée. Les albums et playlists gardés en entier en tête (un clic les ouvre ICI, `?c=`),
//! puis les titres ; la place prise en tête. Tout vient du moteur (`offlineDevice` : le modèle de
//! l'appareil, d'après la base des transferts). Non portés : passer hors ligne, la tenue à jour, la
//! barre d'outils d'une playlist ouverte, l'avis du serveur qui prépare à son rythme.

use gpui::{AnyElement, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use serde_json::{Value, json};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::route::{self, Route};
use tentacle_gpui_kit::{engine, t, theme};

use crate::components::artwork::Artwork;
use crate::components::collection_header::{Header, collection_header};
use crate::components::scene::after;
use crate::components::track_list::{ListShape, track_list};
use crate::components::track_row::RowShape;
use crate::components::{empty, heading};
use crate::data::models::Track;
use crate::data::{door, offline};
use crate::paths;
use crate::player::actions;
use crate::theme as oc;

pub struct DeviceView {
    open: Option<String>,
    model: Option<Value>,
    seen: Option<u64>,
}

impl DeviceView {
    pub fn new(route: &Route, _cx: &mut Context<Self>) -> Self {
        Self {
            open: route.query_value("c").map(str::to_owned),
            model: None,
            seen: None,
        }
    }

    /// Le modèle de l'appareil, redemandé à chaque changement de la musique gardée.
    fn refresh(&mut self, cx: &mut Context<Self>) {
        let generation = offline::generation(cx);
        if self.seen == Some(generation) {
            return;
        }
        let Some(kept) = offline::kept(cx) else { return };
        self.seen = Some(generation);
        let ask = json!({ "type": "offlineDevice", "kept": kept.tracks, "collections": kept.collections });
        let client = engine::client(cx);
        cx.spawn(async move |view, cx| {
            if let Ok(told) = door::ask(&client, ask).await {
                let _ = view.update(cx, |view, cx| {
                    view.model = Some(told);
                    cx.notify();
                });
            }
        })
        .detach();
    }
}

fn tracks_of(value: &Value) -> Vec<Track> {
    Track::list(Some(value))
}

fn card(collection: &Value, bytes: Option<i64>, cx: &mut Context<DeviceView>) -> AnyElement {
    let p = theme::palette();
    let oc = oc::palette();
    let key = collection["key"].as_str().unwrap_or_default().to_owned();
    let title = collection["title"].as_str().unwrap_or_default().to_owned();
    let count = collection["tracks"].as_array().map_or(0, Vec::len);
    let mut detail = collection["subtitle"]
        .as_str()
        .map_or_else(|| t!("music:count.tracks", count = count), str::to_owned);
    if let Some(bytes) = bytes {
        detail = format!("{detail} · {}", offline::size(Some(bytes)));
    }
    let to = format!("{}?c={}", paths::DEVICE, paths::encode(&key));
    div()
        .id(SharedString::from(format!("octave-device-{key}")))
        .flex()
        .flex_col()
        .gap_2()
        .w(px(160.0))
        .p_2()
        .rounded(oc::RADIUS_ART)
        .cursor_pointer()
        .hover(move |style| style.bg(oc.hover))
        .child(
            div().rounded(oc::RADIUS_ART).shadow(oc::shadow_art()).child(
                Artwork::new(
                    SharedString::from(format!("octave-device-art-{key}")),
                    collection["artworkUrl"].as_str(),
                    px(144.0),
                )
                .label(title.clone())
                .render(cx),
            ),
        )
        .child(
            div()
                .truncate()
                .text_sm()
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .child(title),
        )
        .child(
            div()
                .truncate()
                .text_size(px(13.0))
                .text_color(p.text_tertiary)
                .child(detail),
        )
        .on_click(move |_, _, cx| route::navigate(to.as_str(), cx))
        .into_any_element()
}

impl Render for DeviceView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.refresh(cx);
        let kept = offline::kept(cx).unwrap_or_default();
        let model = self.model.clone().unwrap_or_default();
        let collections: Vec<Value> = model["model"]["collections"].as_array().cloned().unwrap_or_default();
        let open = self
            .open
            .as_ref()
            .and_then(|key| collections.iter().find(|c| c["key"].as_str() == Some(key)).cloned());
        let tracks = match &open {
            Some(collection) => tracks_of(&collection["tracks"]),
            None => tracks_of(&model["model"]["tracks"]),
        };
        let context = open.as_ref().map_or("device".to_owned(), |c| {
            format!("device:{}", c["key"].as_str().unwrap_or_default())
        });
        // La place d'une collection ouverte (et de chaque carte) : non dite ici (rapport).
        let meta = if open.is_some() {
            t!("music:count.tracks", count = tracks.len())
        } else {
            // L'espace libre du disque (`useDiskInfo`), quand l'hôte sait le mesurer.
            let free = tentacle_gpui_kit::device::free_space()
                .map(|bytes| format!(" · {}", t!("musicOffline:view.free", size = offline::size(Some(bytes)))));
            format!(
                "{} · {}{}",
                t!("music:count.tracks", count = tracks.len()),
                t!("musicOffline:view.used", size = offline::size(Some(kept.bytes))),
                free.unwrap_or_default()
            )
        };
        let (play, shuffle, ctx_play, ctx_shuffle) = (tracks.clone(), tracks.clone(), context.clone(), context.clone());
        let title = open
            .as_ref()
            .and_then(|c| c["title"].as_str().map(str::to_owned))
            .unwrap_or_else(|| t!("mueOctave:downloaded"));
        let header = collection_header(
            Header {
                id: SharedString::from("octave-device"),
                kicker: t!("musicOffline:view.kicker"),
                title,
                artwork_url: open.as_ref().and_then(|c| c["artworkUrl"].as_str().map(str::to_owned)),
                artist: false,
                meta: self.model.is_some().then(|| div().child(meta).into_any_element()),
                can_play: !tracks.is_empty(),
                emblem: open.is_none().then_some(Icon::DownloadSimpleFill),
                mosaic: Vec::new(),
                color_from: None,
                description: None,
                extra: Vec::new(),
            },
            move |cx| actions::play_list(&play, 0, Some(ctx_play.clone()), cx),
            move |cx| actions::play_shuffled(&shuffle, ctx_shuffle.clone(), cx),
            window,
            cx,
        );
        let mut body: Vec<AnyElement> = Vec::new();
        // « Tenir à jour les playlists gardées » (`AutoSyncSetting variant="inline"`), en ligne seulement.
        if open.is_none() && !tentacle_gpui_kit::connectivity::offline(cx) {
            body.extend(super::settings_autosync::fields(cx).map(|row| {
                div()
                    .mx_2()
                    .px(px(super::settings_line::PAD))
                    .py(px(4.0))
                    .rounded(crate::theme::RADIUS_PANEL)
                    .bg(crate::theme::palette().hover)
                    .child(row)
                    .into_any_element()
            }));
        }
        if self.model.is_some() && model["model"]["tracks"].as_array().is_none_or(Vec::is_empty) {
            body.push(
                empty::empty(
                    t!("musicOffline:view.empty"),
                    Some(t!("musicOffline:view.emptyHint")),
                    Vec::new(),
                )
                .into_any_element(),
            );
        }
        if open.is_none() && !collections.is_empty() {
            let cards: Vec<AnyElement> = collections.iter().map(|c| card(c, None, cx)).collect();
            body.push(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(18.0))
                    .child(heading(t!("musicOffline:view.collections")))
                    .child(div().flex().flex_wrap().gap(px(18.0)).children(cards))
                    .into_any_element(),
            );
        }
        if !tracks.is_empty() {
            let shape = ListShape {
                row: RowShape {
                    artwork: true,
                    album: open.is_none(),
                },
                header: open.is_some(),
                ..ListShape::default()
            };
            let list = track_list("octave-device-list", &tracks, &context, shape, window, cx);
            body.push(match open {
                Some(_) => list.into_any_element(),
                None => div()
                    .flex()
                    .flex_col()
                    .gap(px(18.0))
                    .child(heading(t!("musicOffline:view.tracks")))
                    .child(list)
                    .into_any_element(),
            });
        }
        div().child(header).child(after().gap(px(46.0)).children(body))
    }
}
