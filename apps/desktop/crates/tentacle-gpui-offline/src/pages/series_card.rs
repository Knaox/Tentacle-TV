//! LA CARTE D'UNE SÉRIE EN ROUTE : ses épisodes ensemble, leur part commune, leurs gestes d'un bloc. Une série
//! entière tient sur une ligne ; le chevron la déplie.

use gpui::{Context, Div, SharedString, div, prelude::*, px};
use tentacle_client::{OfflineListEntry, OfflineStatus};
use tentacle_core::offline::rules::catalog::OfflineQueueLot;
use tentacle_gpui_kit::components::{ButtonSize, ConfirmSpec, IconButton, confirm_dialog, modal};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, i18n, t};

use super::cards::{GESTURES, THUMB, drop_button, figure, ink, toggle, tone};
use super::downloads::DownloadsPage;
use super::parts::{gauge, quiet, strong, thumb};
use super::words;
use crate::queue::gestures::{to_pause, to_resume};
use crate::queue::pictures::Art;
use crate::queue::rate::now_ms;
use crate::queue::step;

/// Une série en route : ses épisodes ensemble, leurs gestes ensemble.
pub(super) fn series(
    page: &DownloadsPage,
    (key, name): (&str, &str),
    waiting: &[OfflineListEntry],
    landed: &[OfflineListEntry],
    cx: &mut Context<DownloadsPage>,
) -> Div {
    let p = theme::palette();
    let now = now_ms();
    let queue = page.queue.read(cx);
    // La même règle que pour tout le lot, restreinte à ces épisodes.
    let seed = OfflineQueueLot {
        members: landed.iter().map(|entry| entry.file.id as f64).collect(),
        peak_ratio: None,
    };
    let (_, progress) = step(Some(&seed), landed.iter().chain(waiting), queue.rates(), now);
    let share = progress.and_then(|lot| lot.ratio).unwrap_or(0.0) as f32;
    let running = waiting
        .iter()
        .find(|entry| entry.file.status == OfflineStatus::Downloading);
    let failed = waiting.iter().find(|entry| entry.file.status == OfflineStatus::Error);
    let shown = running.or(failed).unwrap_or(&waiting[0]);
    let pace = progress.and_then(|lot| words::pace(lot.bytes_per_second, lot.eta_seconds));
    let state = pace.unwrap_or_else(|| words::state(shown, queue.rates(), now));
    let whole = landed.len() + waiting.len();
    let arrived = if landed.is_empty() {
        t!("downloads:episodesCount", count = whole)
    } else {
        t!("mueDownloads:groupArrived", count = whole, done = landed.len())
    };
    let picture = (queue.pictures.of(shown, Art::Scene)).or_else(|| queue.pictures.of(shown, Art::Wide));
    let (pause, resume) = (to_pause(waiting), to_resume(waiting));
    let (stop, retry) = (!pause.is_empty(), pause.is_empty() && failed.is_some());
    let files = if stop { pause } else { resume };
    let every: Vec<i64> = waiting.iter().map(|entry| entry.file.id).collect();
    let open = page.unfolded.contains(key);
    let (fold, title_of) = (key.to_owned(), name.to_owned());
    div()
        .relative()
        .children(bench::probe(format!("offline.series.{name}")))
        .flex()
        .items_center()
        .gap(px(18.0))
        .child(thumb(format!("offline-queue-{key}"), picture, None, THUMB, px(12.0)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(strong(name.to_owned(), 16.0))
                .child(quiet(format!("{arrived}, {state}"), 14.0, tone(shown)))
                .child(
                    gauge(
                        share,
                        4.0,
                        if running.is_some() {
                            p.accent
                        } else {
                            ink(shown.file.status)
                        },
                    )
                    .mt(px(9.0)),
                ),
        )
        .child(figure(Some(share), false))
        .child(
            div()
                .flex()
                .flex_none()
                .min_w(px(GESTURES))
                .items_center()
                .justify_end()
                .gap(px(8.0))
                .child(
                    toggle(format!("offline.series.{name}.toggle"), stop, retry).on_click(cx.listener(
                        move |page, _, _, cx| {
                            let files = files.clone();
                            page.queue.update(cx, |queue, cx| {
                                if stop {
                                    queue.pause(files, cx);
                                } else {
                                    queue.resume(files, cx);
                                }
                            });
                        },
                    )),
                )
                .child(
                    IconButton::new(
                        SharedString::from(format!("offline.series.{name}.fold")),
                        if open { Icon::CaretUp } else { Icon::CaretDown },
                    )
                    .size(ButtonSize::Small)
                    .title(t!(
                        if open {
                            "downloads:sectionCollapse"
                        } else {
                            "downloads:sectionExpand"
                        },
                        title = title_of
                    ))
                    .on_click(cx.listener(move |page, _, _, cx| page.fold(&fold, cx))),
                )
                .child(
                    drop_button(format!("offline.series.{name}.remove"))
                        .on_click(cx.listener(move |page, _, _, cx| confirm_group(page, every.clone(), cx))),
                ),
        )
}

/// Retirer une série de la file : ce qui n'est pas fini s'en va, ce qui est arrivé reste.
fn confirm_group(page: &DownloadsPage, files: Vec<i64>, cx: &mut Context<DownloadsPage>) {
    let spec = ConfirmSpec {
        title: t!("mueDownloads:removeGroupTitle", count = files.len()).into(),
        message: i18n::tr("mueDownloads:removeGroupMessage").into(),
        confirm: i18n::tr("mueDownloads:remove").into(),
        cancel: i18n::tr("common:cancel").into(),
        danger: true,
    };
    let queue = page.queue.clone();
    confirm_dialog(cx, spec, move |_, _, cx| {
        modal::close(cx);
        queue.update(cx, |queue, cx| queue.remove(files.clone(), cx));
    });
}
