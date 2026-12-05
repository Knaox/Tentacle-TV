//! UNE LIGNE de la page des titres gardés (`DownloadRow.tsx`, `ui/RowThumb.tsx`) : la vignette, le
//! titre (un clic ouvre sa fiche `/media/…`, servie hors ligne par le moteur), l'état et la variante, la jauge pendant le
//! transfert, puis les petites actions — pause, reprise, suppression.
use gpui::{AnyElement, Context, Div, SharedString, div, prelude::*, px, relative};
use tentacle_client::{OfflineListEntry, OfflineStatus, kept_line};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, tip};
use tentacle_gpui_kit::{Icon, bench, i18n, icon, route, t, theme};

use super::downloads::DownloadsPage;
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

/// Le nom d'une ligne (M-14, règle du moteur `kept_line`) : « S2 · É5 — titre » dans la section de sa
/// série, la série devant hors d'elle (les transferts) ; un film, son titre.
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

/// `hide_series` : dans la section de sa série, l'épisode ne la répète pas (`hideSeries`) ; `selected` :
/// en sélection (I-19), la case de la ligne — son clic la coche, ses actions se taisent.
pub fn row(
    entry: &OfflineListEntry,
    (hide_series, selected): (bool, Option<bool>),
    comma: bool,
    cx: &mut Context<DownloadsPage>,
) -> AnyElement {
    let p = theme::palette();
    let file = &entry.file;
    let status = file.status;
    let id = file.id;
    let item_id = file.item_id.clone();
    let playable = status == OfflineStatus::Complete;
    // « Original » ou « Allégé 720p » (`variantLabel`).
    let variant = match &file.preset {
        Some(preset) => format!(
            "{} {}p",
            i18n::tr("downloads:variantLight"),
            preset.trim_start_matches('p')
        ),
        None => i18n::tr("downloads:variantOriginal"),
    };
    let size = format::bytes(file.expected_size.or(Some(file.bytes_done)), comma);
    let detail = [status_label(status), variant, size].join(" · ");
    let gauge = (!playable && status != OfflineStatus::Canceled).then(|| {
        let share = progress(entry).unwrap_or(0.0);
        div()
            .h(px(4.0))
            .w_full()
            .rounded(px(2.0))
            .overflow_hidden()
            .bg(p.gauge_track)
            .child(div().h_full().w(relative(share)).bg(theme::gauge_gradient()))
    });
    let action = |name: &str, glyph: Icon, label: &str, gesture: Gesture, cx: &mut Context<DownloadsPage>| {
        small_action(format!("offline.row.{id}.{name}"), glyph, label, false)
            .on_click(cx.listener(move |page, _, _, cx| page.gesture(id, gesture, cx)))
    };
    let active = matches!(
        status,
        OfflineStatus::Queued | OfflineStatus::Downloading | OfflineStatus::Paused | OfflineStatus::Error
    );
    // `DownloadRow` : pause, reprise, « Réessayer », « Annuler le transfert », lecture, suppression.
    let actions: Div = div()
        .flex()
        .flex_none()
        .items_center()
        .gap(px(4.0))
        .when(
            matches!(status, OfflineStatus::Downloading | OfflineStatus::Queued),
            |row| row.child(action("pause", Icon::Pause, "downloads:pause", Gesture::Pause, cx)),
        )
        .when(status == OfflineStatus::Paused, |row| {
            row.child(action("resume", Icon::Play, "downloads:resume", Gesture::Resume, cx))
        })
        .when(status == OfflineStatus::Error, |row| {
            // `RetryAction` : `btn btn-accent btn-sm`, la flèche qui tourne et « Réessayer ».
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
        // Sur l'appareil : « Lire » (`handlePlay` → `/watch/<id>` ; le lecteur prend le fichier local).
        .when(playable, |row| {
            let item_id = file.item_id.clone();
            let label = if entry.index_number.is_some() {
                "downloads:episodePlay"
            } else {
                "downloads:localPlayback"
            };
            row.child(
                small_action(format!("offline.row.{id}.play"), Icon::Play, label, false)
                    .on_click(move |_, _, cx| route::navigate(format!("/watch/{item_id}"), cx)),
            )
        })
        .child({
            let title = title_of(entry, false);
            small_action(
                format!("offline.row.{id}.remove"),
                Icon::Trash,
                "downloads:delete",
                true,
            )
            .on_click(cx.listener(move |_, _, _, cx| super::confirm::open(id, title.clone(), cx)))
        });
    div()
        .id(SharedString::from(format!("offline.row.{id}")))
        .flex()
        .items_center()
        .gap(px(14.0))
        .px(px(20.0))
        .py(px(12.0))
        .hover(|style| style.bg(p.fill_faint))
        .when_some(selected, |row, on| {
            row.cursor_pointer()
                .when(on, |row| row.bg(p.accent_soft))
                .on_click(cx.listener(move |page, _, _, cx| page.toggle(id, cx)))
                .child(tentacle_gpui_kit::components::check(on))
        })
        .child(
            // `RowThumb` : 92 × 52, l'image du titre lue sur le disque, sinon le repère.
            {
                let picture = super::thumb::thumb(&file.item_id, entry.index_number.is_some(), cx);
                div()
                    .relative()
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .w(px(92.0))
                    .h(px(52.0))
                    .rounded(px(8.0))
                    .overflow_hidden()
                    .bg(p.surface_2)
                    .map(|frame| match picture {
                        Some(picture) => frame.child(
                            gpui::img(picture)
                                .absolute()
                                .size_full()
                                .rounded(px(8.0))
                                .object_fit(gpui::ObjectFit::Cover),
                        ),
                        None => frame.child(icon(Icon::FilmStrip, px(20.0), p.text_quaternary)),
                    })
            },
        )
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_w_0()
                .gap(px(6.0))
                .child(
                    div()
                        .id(SharedString::from(format!("offline.row.{id}.title")))
                        .truncate()
                        .text_size(px(15.0))
                        .line_height(px(20.6))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .when(playable && selected.is_none(), |title| {
                            title
                                .cursor_pointer()
                                .on_click(move |_, _, cx| route::navigate(format!("/media/{item_id}"), cx))
                        })
                        .child(title_of(entry, hide_series)),
                )
                .children(gauge)
                .child(
                    div()
                        .text_size(px(12.0))
                        .line_height(px(16.0))
                        .text_color(p.text_tertiary)
                        .child(detail),
                ),
        )
        .when(selected.is_none(), |row| row.child(actions))
        .into_any_element()
}

/// `SmallAction` : `icon-btn btn-sm` (32), le glyphe de 16 ; `danger` : à l'encre d'erreur, survol rouge.
fn small_action(id: String, glyph: Icon, label: &str, danger: bool) -> gpui::Stateful<Div> {
    let p = theme::palette();
    let ink = if danger { p.status_error_fg } else { p.text_secondary };
    div()
        .id(SharedString::from(id.clone()))
        .relative()
        .children(bench::probe(id))
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(32.0))
        .rounded(theme::RADIUS_PILL)
        .cursor_pointer()
        .hover(move |style| style.bg(if danger { p.danger_surface } else { p.fill_soft }))
        .tooltip(tip(i18n::tr(label)))
        .child(icon(glyph, px(16.0), ink))
}
