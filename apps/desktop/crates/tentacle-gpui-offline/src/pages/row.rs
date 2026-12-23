//! UNE LIGNE des titres gardés (`.ln`) : l'image, le titre (un clic ouvre sa fiche, servie hors ligne par
//! le moteur), la variante et la taille ; pendant le transfert, son ruban, où il en est et ce qu'il reste.
//! À droite ses gestes.
use std::time::Instant;

use gpui::{AnyElement, Context, Div, Pixels, SharedString, Stateful, div, prelude::*, px, size};
use tentacle_client::{OfflineListEntry, OfflineStatus, kept_line};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, IconButton, check};
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::ribbon::{Ribbon, RibbonSource};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, comeback, i18n, route, t};

use super::disk::size_of;
use super::downloads::DownloadsPage;
use super::rate::left_label;
use super::thumb::{Art, art};
use crate::ask::Gesture;
use crate::format;

/// L'état écrit (`downloads:status…`).
fn status_label(status: OfflineStatus) -> String {
    i18n::tr(match status {
        OfflineStatus::Queued => "downloads:statusQueued",
        OfflineStatus::Downloading => "downloads:statusDownloading",
        OfflineStatus::Paused => "downloads:statusPaused",
        OfflineStatus::Complete => "downloads:statusComplete",
        OfflineStatus::Error => "downloads:statusError",
        OfflineStatus::Canceled => "downloads:statusCanceled",
    })
}

/// Le nom d'une ligne (M-14, règle du moteur `kept_line`) : « S2 · É5 — titre » sous sa série, la série
/// devant hors d'elle (les transferts) ; un film, son titre.
pub fn title_of(entry: &OfflineListEntry, hide_series: bool) -> String {
    let line = kept_line(entry, hide_series);
    match line.key {
        Some(key) => t!(
            key,
            series = line.series,
            season = line.season,
            episode = line.episode,
            title = line.title
        ),
        None => line.title,
    }
}

/// La part transférée, de 0 à 1 ; `None` sans taille attendue.
pub fn progress(entry: &OfflineListEntry) -> Option<f32> {
    let total = entry.file.expected_size.filter(|total| *total > 0)?;
    Some((entry.file.bytes_done as f32 / total as f32).clamp(0.0, 1.0))
}

/// « Original » ou « Allégé 720p ».
pub(super) fn variant(entry: &OfflineListEntry) -> String {
    match &entry.file.preset {
        Some(preset) => format!(
            "{} {}p",
            i18n::tr("downloads:variantLight"),
            preset.trim_start_matches('p')
        ),
        None => i18n::tr("downloads:variantOriginal"),
    }
}

/// Où en est un transfert : la part, puis le temps et le débit s'ils sont connus, sinon son état.
fn transfer_label(entry: &OfflineListEntry, rate: Option<f64>, comma: bool) -> String {
    let file = &entry.file;
    let mut said: Vec<String> = Vec::new();
    said.extend(progress(entry).map(|part| t!("mueDetail:transferPercent", percent = (part * 100.0).floor())));
    match (file.status, rate, file.expected_size) {
        (OfflineStatus::Downloading, Some(rate), Some(total)) => {
            said.push(left_label((total - file.bytes_done).max(0) as f64 / rate));
            said.push(t!(
                "downloads:transferRate",
                rate = format::bytes(Some(rate as i64), comma)
            ));
        }
        _ => said.push(status_label(file.status)),
    }
    said.join(", ")
}

/// Un rond d'une ligne ; sa bulle dit ce qu'il fait.
pub(super) fn round(id: String, glyph: Icon, label: &str) -> IconButton {
    IconButton::new(SharedString::from(id), glyph).title(i18n::tr(label))
}

/// Le squelette d'une ligne : l'image, le texte, les gestes.
pub(super) fn line(id: String, picture: Div, body: Div, gestures: Option<Div>) -> Stateful<Div> {
    let id = SharedString::from(id);
    div()
        .id(id.clone())
        .relative()
        .children(bench::probe(id))
        .flex()
        .items_center()
        .gap(px(16.0))
        .py(px(14.0))
        .child(picture)
        .child(body.flex_1().min_w_0())
        .children(gestures)
}

/// Les coins d'une vignette de ligne.
const THUMB_RADIUS: Pixels = px(7.0);

pub(super) fn picture(id: String, url: Option<String>, (width, height): (f32, f32)) -> Div {
    let radius = THUMB_RADIUS;
    div()
        .relative()
        .flex_none()
        .w(px(width))
        .h(px(height))
        .rounded(radius)
        .bg(theme::palette().surface_2)
        .child(
            ImageBox::new(SharedString::from(id), url)
                .display_size(size(px(width), px(height)))
                .rounded(radius),
        )
}

pub(super) fn name(text: String) -> Div {
    div()
        .truncate()
        .text_size(px(15.0))
        .line_height(px(22.5))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(theme::palette().text_primary)
        .child(text)
}

pub(super) fn small(text: String) -> Div {
    div()
        .truncate()
        .text_size(px(14.0))
        .line_height(px(21.0))
        .text_color(theme::palette().text_tertiary)
        .child(text)
}

pub(super) const POSTER: (f32, f32) = (46.0, 69.0);
const STILL: (f32, f32) = (92.0, 52.0);

/// Les gestes d'une ligne : pause, reprise, « Réessayer », annuler, lire, retirer.
fn gestures(entry: &OfflineListEntry, cx: &mut Context<DownloadsPage>) -> Div {
    let (id, status) = (entry.file.id, entry.file.status);
    let action = |name: &str, glyph: Icon, label: &str, gesture: Gesture, cx: &mut Context<DownloadsPage>| {
        round(format!("offline.row.{id}.{name}"), glyph, label)
            .on_click(cx.listener(move |page, _, _, cx| page.gesture(id, gesture, cx)))
    };
    let running = matches!(status, OfflineStatus::Downloading | OfflineStatus::Queued);
    let active = running || matches!(status, OfflineStatus::Paused | OfflineStatus::Error);
    let (item_id, title) = (entry.file.item_id.clone(), title_of(entry, false));
    div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(10.0))
        .when(running, |row| {
            row.child(action("pause", Icon::PauseFill, "downloads:pause", Gesture::Pause, cx))
        })
        .when(status == OfflineStatus::Paused, |row| {
            row.child(action(
                "resume",
                Icon::PlayFill,
                "downloads:resume",
                Gesture::Resume,
                cx,
            ))
        })
        .when(status == OfflineStatus::Error, |row| {
            row.child(
                Button::new(
                    SharedString::from(format!("offline.row.{id}.retry")),
                    i18n::tr("downloads:retry"),
                )
                .variant(ButtonVariant::Accent)
                .size(ButtonSize::Small)
                .icon(Icon::ArrowsClockwise)
                .on_click(cx.listener(move |page, _, _, cx| page.gesture(id, Gesture::Resume, cx))),
            )
        })
        .when(active, |row| {
            row.child(action(
                "cancel",
                Icon::X,
                "downloads:cancelTransfer",
                Gesture::Cancel,
                cx,
            ))
        })
        // Sur l'appareil : « Lire » (`/watch/<id>` ; le lecteur prend le fichier local).
        .when(status == OfflineStatus::Complete, |row| {
            let label = if entry.index_number.is_some() {
                "downloads:episodePlay"
            } else {
                "downloads:localPlayback"
            };
            row.child(
                round(format!("offline.row.{id}.play"), Icon::PlayFill, label)
                    .on_click(move |_, _, cx| route::navigate(format!("/watch/{item_id}"), cx)),
            )
        })
        .child(
            round(format!("offline.row.{id}.remove"), Icon::Trash, "downloads:delete")
                .on_click(cx.listener(move |_, _, _, cx| super::confirm::open(id, title.clone(), cx))),
        )
}

/// `hide_series` : sous la ligne de sa série, l'épisode ne la répète pas ; `selected` : en sélection
/// (I-19), la case de la ligne — son clic la coche, ses gestes se taisent.
pub fn row(
    page: &DownloadsPage,
    entry: &OfflineListEntry,
    (hide_series, selected): (bool, Option<bool>),
    comma: bool,
    cx: &mut Context<DownloadsPage>,
) -> AnyElement {
    let p = theme::palette();
    let file = &entry.file;
    let (id, complete) = (file.id, file.status == OfflineStatus::Complete);
    // Un épisode sous sa série : sa vignette ; ailleurs, une affiche.
    let (art_kind, shape) = match (entry.index_number.is_some(), hide_series) {
        (true, true) => (Art::Still, STILL),
        (true, false) => (Art::Series, POSTER),
        _ => (Art::Poster, POSTER),
    };
    // Un transfert n'a pas encore ses images sur le disque : l'affiche du serveur en attendant.
    let url = art(&file.item_id, art_kind).or_else(|| page.remote.get(&file.item_id).cloned());
    let mut body = div().child({
        let item_id = file.item_id.clone();
        div()
            .id(SharedString::from(format!("offline.row.{id}.title")))
            .when(complete && selected.is_none(), |title| {
                title
                    .cursor_pointer()
                    .hover(move |style| style.text_color(p.accent))
                    .on_click(move |_, _, cx| route::navigate(format!("/media/{item_id}"), cx))
            })
            .child(name(title_of(entry, hide_series)))
    });
    body = if complete {
        let size = format::bytes(Some(size_of(entry)), comma);
        body.child(small(format!("{} · {size}", variant(entry))))
    } else {
        let source = RibbonSource::new(&file.item_id, url.as_deref());
        let rate = page.rates.of(id, Instant::now());
        body.child(
            div()
                .mt(px(8.0))
                .mb(px(5.0))
                .max_w(px(460.0))
                .child(Ribbon::new(source).progress(progress(entry).unwrap_or(0.0))),
        )
        .child(small(transfer_label(entry, rate, comma)))
    };
    let actions = selected.is_none().then(|| gestures(entry, cx));
    let row = line(
        format!("offline.row.{id}"),
        picture(format!("offline-thumb-{id}"), url, shape).children(comeback::halo(&file.item_id, THUMB_RADIUS, cx)),
        body,
        actions,
    );
    match selected {
        Some(on) => div()
            .id(SharedString::from(format!("offline.pick.{id}")))
            .flex()
            .items_center()
            .gap(px(14.0))
            .cursor_pointer()
            .hover(move |style| style.bg(p.fill_faint))
            .on_click(cx.listener(move |page, _, _, cx| page.toggle(id, cx)))
            .child(check(on))
            .child(row.flex_1().min_w_0())
            .into_any_element(),
        None => row.into_any_element(),
    }
}
