//! « Garder » un album ou une playlist ENTIERS — `offline/KeepCollectionButton.tsx` : un rond de 48 à
//! côté des autres gestes de la tête, une forme qui change d'état : le glyphe au trait (« Garder … hors
//! ligne ») ; l'anneau qui se remplit (le clic ouvre « Sur cet appareil ») ; gardé (glyphe plein, ton de
//! réussite) ou en défaut — le clic ouvre un petit menu : la place prise, garder ce qui manque,
//! réessayer, retirer (jamais au premier clic). Rien sans la porte du hors ligne.

use gpui::{AnyElement, App, Bounds, Hsla, Pixels, SharedString, Window, canvas, div, point, prelude::*, px};
use serde_json::{Value, json};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{components, route, t, theme};

use crate::data::models::Track;
use crate::data::offline;
use crate::paths;
use crate::theme as oc;

/// `ProgressRing` : 22 de côté, trait de 2,5, la piste à 0,25 de la couleur, l'arc plein.
pub fn ring(fraction: f32, color: Hsla) -> gpui::Canvas<()> {
    const STROKE: f32 = 2.5;
    canvas(
        |_, _, _| (),
        move |bounds: Bounds<Pixels>, _, window: &mut Window, _: &mut App| {
            let center = bounds.center();
            let radius = f32::from(bounds.size.width.min(bounds.size.height)) / 2.0 - STROKE / 2.0;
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
            let mut track = gpui::PathBuilder::stroke(px(STROKE));
            track.add_polygon(&arc(1.0), true);
            if let Ok(path) = track.build() {
                window.paint_path(path, color.opacity(0.25));
            }
            if fraction > 0.0 {
                let mut paint = gpui::PathBuilder::stroke(px(STROKE));
                paint.add_polygon(&arc(fraction.min(1.0)), false);
                if let Ok(path) = paint.build() {
                    window.paint_path(path, color);
                }
            }
        },
    )
    .size_full()
}

/// Ce que dit la tête d'un album (`kind` « album ») ou d'une playlist.
pub struct KeepSubject<'a> {
    pub kind: &'static str,
    pub collection_key: String,
    pub title: String,
    pub subtitle: Option<String>,
    pub tracks: &'a [Track],
}

fn round(id: SharedString) -> gpui::Stateful<gpui::Div> {
    let oc = oc::palette();
    div()
        .id(id.clone())
        .relative()
        // Un repère de banc (inerte hors banc) : « Garder » se touche par le canal (`octave-keep-<collection>`).
        .children(tentacle_gpui_kit::bench::probe(id))
        .flex()
        .size(px(52.0))
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(oc.base.fill_medium)
        .cursor_pointer()
        .hover(move |style| style.bg(oc.base.fill_strong))
}

pub fn keep_button(subject: KeepSubject, cx: &mut App) -> Option<AnyElement> {
    let kept = offline::kept(cx)?;
    if !kept.visible || subject.tracks.is_empty() {
        return None;
    }
    let whole_key = format!("{}:{}", subject.kind, subject.collection_key);
    let told = offline::collection(&whole_key, subject.tracks, cx)?;
    let p = theme::palette();
    let tracks = subject.tracks.to_vec();
    // Nommer chaque titre d'une longue playlist se fait au geste (ou menu ouvert), pas à chaque rendu.
    let collection = {
        let (key, kind, tracks) = (whole_key.clone(), subject.kind, tracks.clone());
        let (title, subtitle) = (subject.title.clone(), subject.subtitle.clone());
        move || {
            let keys: Vec<&str> = tracks.iter().map(|track| track.key.as_str()).collect();
            json!({ "key": key, "kind": kind, "title": title, "subtitle": subtitle, "trackKeys": keys })
        }
    };
    let id = SharedString::from(format!("octave-keep-{whole_key}"));
    let summary = &told["summary"];
    let keepable = told["keepable"].as_bool().unwrap_or(false);
    let label = |key: &str| t!(key);
    match summary["phase"].as_str().unwrap_or("none") {
        "none" => {
            if !keepable {
                return None;
            }
            let tip = label(if subject.kind == "album" {
                "musicOffline:keepAlbum"
            } else {
                "musicOffline:keepPlaylist"
            });
            Some(
                round(id)
                    .tooltip(components::tip(tip))
                    .child(icon(Icon::DownloadSimple, px(22.0), p.text_primary))
                    .on_click(move |_, _, cx| offline::keep(&tracks, collection(), cx))
                    .into_any_element(),
            )
        }
        "progress" => {
            let (done, total) = (
                summary["done"].as_u64().unwrap_or(0),
                summary["total"].as_u64().unwrap_or(0),
            );
            let tip = format!(
                "{} · {}",
                t!("musicOffline:progress", done = done, total = total),
                t!("musicOffline:progressOpen")
            );
            let fraction = summary["fraction"].as_f64().unwrap_or(0.0) as f32;
            Some(
                round(id)
                    .tooltip(components::tip(tip))
                    .child(div().size(px(22.0)).child(ring(fraction, oc::palette().accent.into())))
                    .on_click(|_, _, cx| route::navigate(paths::DEVICE, cx))
                    .into_any_element(),
            )
        }
        phase => {
            let failed = phase == "failed";
            let ink = if failed { p.status_error_fg } else { p.status_success_fg };
            let tip = label(if failed {
                "musicOffline:failed"
            } else {
                "musicOffline:kept"
            });
            let button = round(id)
                .tooltip(components::tip(tip))
                .child(icon(Icon::DownloadSimpleFill, px(20.0), ink))
                .on_click({
                    let key = whole_key.clone();
                    move |_, _, cx| super::keep_menu::toggle(&key, cx)
                });
            let menu = super::keep_menu::is_open(&whole_key, cx)
                .then(|| super::keep_menu::menu(&subject, &told, collection(), failed && keepable));
            Some(div().relative().child(button).children(menu).into_any_element())
        }
    }
}

/// La place que le menu dit (« 12 titres gardés · 84 Mio »).
pub fn kept_line(told: &Value) -> String {
    let done = told["summary"]["done"].as_u64().unwrap_or(0);
    format!(
        "{} · {}",
        t!("musicOffline:keptCount", count = done),
        offline::size(told["bytes"].as_i64())
    )
}
