//! LA FILE, une carte par titre : son image, son état en mots de tous les jours, sa part, et ses deux gestes
//! toujours visibles. Une série en route tient sur une carte ; dépliée, elle montre chaque épisode.

use gpui::{AnyElement, Context, Div, SharedString, div, prelude::*, px};
use tentacle_client::{OfflineListEntry, OfflineStatus};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, IconButton, TitleSize, panel, title};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, i18n, t};

use super::downloads::DownloadsPage;
use super::parts::{gauge, quiet, strong, thumb};
use super::words;
use crate::queue::group::Card;
use crate::queue::outlook::cut;
use crate::queue::pictures::Art;
use crate::queue::rate::now_ms;

pub(super) const THUMB: (f32, f32) = (128.0, 72.0);
/// La place des gestes d'une carte : les pourcentages s'alignent d'une carte à l'autre.
pub(super) const GESTURES: f32 = 178.0;
const SMALL_THUMB: (f32, f32) = (78.0, 44.0);
/// Ce qu'on montre d'abord d'une longue file, et ce que chaque « Afficher de plus » ajoute.
pub const FIRST: usize = 12;
pub const MORE: usize = 40;

/// Une jauge d'un titre : vive tant qu'il arrive, éteinte à l'arrêt, rouge en échec.
pub(super) fn ink(status: OfflineStatus) -> gpui::Rgba {
    let p = theme::palette();
    match status {
        OfflineStatus::Downloading => p.accent,
        OfflineStatus::Error => p.status_error_fg,
        _ => p.text_tertiary,
    }
}

/// La couleur des mots d'un état : un échec se voit, le reste reste calme.
pub(super) fn tone(entry: &OfflineListEntry) -> gpui::Rgba {
    let p = theme::palette();
    match entry.file.status {
        OfflineStatus::Error => p.status_error_fg,
        _ if cut(entry) => p.status_warning_fg,
        _ => p.text_tertiary,
    }
}

/// Le geste qui change l'état : son icône et son mot, toujours écrits.
pub(super) fn toggle(id: String, stop: bool, retry: bool) -> Button {
    let (glyph, label) = match (stop, retry) {
        (true, _) => (Icon::PauseFill, "mueDownloads:pause"),
        (_, true) => (Icon::ArrowsClockwise, "downloads:retry"),
        _ => (Icon::PlayFill, "downloads:resume"),
    };
    Button::new(SharedString::from(id), i18n::tr(label))
        .icon(glyph)
        .size(ButtonSize::Small)
        .variant(if retry {
            ButtonVariant::Accent
        } else {
            ButtonVariant::Soft
        })
}

pub(super) fn drop_button(id: String) -> IconButton {
    IconButton::new(SharedString::from(id), Icon::X)
        .size(ButtonSize::Small)
        .title(i18n::tr("mueDownloads:remove"))
}

/// Les gestes d'un titre ; `compact` : sous sa série, la pause n'a que son icône — le mot est déjà sur la carte.
fn gestures(entry: &OfflineListEntry, compact: bool, cx: &mut Context<DownloadsPage>) -> Div {
    let (id, status) = (entry.file.id, entry.file.status);
    let stop = matches!(status, OfflineStatus::Downloading | OfflineStatus::Queued);
    let retry = status == OfflineStatus::Error;
    let name = words::name(entry, false);
    let nothing_yet = entry.file.bytes_done == 0;
    let (word, glyph, label) = if stop {
        ("pause", Icon::PauseFill, "mueDownloads:pause")
    } else if retry {
        ("retry", Icon::ArrowsClockwise, "downloads:retry")
    } else {
        ("resume", Icon::PlayFill, "downloads:resume")
    };
    let key = format!("offline.row.{id}.{word}");
    let turn = cx.listener(move |page, _, _, cx| {
        page.queue.update(cx, |queue, cx| {
            if stop {
                queue.pause(vec![id], cx);
            } else {
                queue.resume(vec![id], cx);
            }
        });
    });
    let turn = if compact && !retry {
        IconButton::new(SharedString::from(key), glyph)
            .size(ButtonSize::Small)
            .title(i18n::tr(label))
            .on_click(turn)
            .into_any_element()
    } else {
        toggle(key, stop, retry).on_click(turn).into_any_element()
    };
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_end()
        .gap(px(8.0))
        .when(!compact, |row| row.min_w(px(GESTURES)))
        .when(status != OfflineStatus::Canceled, |row| row.child(turn))
        .child(
            drop_button(format!("offline.row.{id}.remove")).on_click(cx.listener(move |page, _, _, cx| {
                // Rien n'en est arrivé : rien à perdre, rien à confirmer.
                if nothing_yet {
                    page.queue.update(cx, |queue, cx| queue.remove(vec![id], cx));
                } else {
                    super::confirm::open(id, name.clone(), cx);
                }
            })),
        )
}

/// La part, en chiffres, à sa place tenue : elle ne pousse rien en changeant.
pub(super) fn figure(share: Option<f32>, compact: bool) -> Div {
    let width = if compact { 52.0 } else { 70.0 };
    div()
        .flex_none()
        .w(px(width))
        .flex()
        .justify_end()
        .text_color(theme::palette().text_primary)
        .children(share.map(|share| match compact {
            true => strong(words::percent(share), 14.0).into_any_element(),
            false => title(words::percent(share), TitleSize::D3).into_any_element(),
        }))
}

fn single(page: &DownloadsPage, entry: &OfflineListEntry, compact: bool, cx: &mut Context<DownloadsPage>) -> Div {
    let (id, status) = (entry.file.id, entry.file.status);
    let share = words::share(entry);
    let (state, wide, poster) = {
        let queue = page.queue.read(cx);
        let film = entry.series_name.is_none();
        (
            words::state(entry, queue.rates(), now_ms()),
            queue.pictures.of(entry, Art::Wide),
            film.then(|| queue.pictures.of(entry, Art::Poster)).flatten(),
        )
    };
    let shape = if compact { SMALL_THUMB } else { THUMB };
    let started = share.unwrap_or(0.0) > 0.0 || status == OfflineStatus::Downloading;
    // La jauge garde sa place avant de commencer : rien ne saute quand le titre part.
    let bar = gauge(share.unwrap_or(0.0), 4.0, ink(status)).when(!started, |bar| bar.opacity(0.0));
    div()
        .relative()
        .children(bench::probe(format!("offline.row.{id}")))
        .flex()
        .items_center()
        .gap(px(if compact { 14.0 } else { 18.0 }))
        .child(thumb(
            format!("offline-row-{id}"),
            wide,
            poster,
            shape,
            px(if compact { 8.0 } else { 12.0 }),
        ))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(strong(words::name(entry, compact), if compact { 14.0 } else { 16.0 }))
                .child(quiet(state, if compact { 13.0 } else { 14.0 }, tone(entry)))
                .child(bar.mt(px(if compact { 5.0 } else { 9.0 }))),
        )
        .child(figure(share.filter(|_| started), compact))
        .child(gestures(entry, compact, cx))
}

/// « Afficher 40 de plus » ; rien quand tout est là.
pub fn more<V: 'static>(
    id: String,
    left: usize,
    cx: &mut Context<V>,
    reveal: impl Fn(&mut V, &mut Context<V>) + 'static,
) -> Option<AnyElement> {
    (left > 0).then(|| {
        div()
            .pt(px(8.0))
            .flex()
            .child(
                Button::new(
                    SharedString::from(id),
                    t!("mueDownloads:showMore", count = left.min(MORE)),
                )
                .size(ButtonSize::Small)
                .icon(Icon::CaretDown)
                .on_click(cx.listener(move |view, _, _, cx| reveal(view, cx))),
            )
            .into_any_element()
    })
}

/// La file entière.
pub fn list(page: &DownloadsPage, cards: &[Card], cx: &mut Context<DownloadsPage>) -> Div {
    let shown = page.shown("", FIRST);
    let mut out = div().flex().flex_col().gap(px(10.0));
    for card in cards.iter().take(shown) {
        let inner = match card {
            Card::Single(entry) => single(page, entry, false, cx),
            Card::Series {
                key,
                name,
                waiting,
                landed,
            } => {
                let head = super::series_card::series(page, (key, name), waiting, landed, cx);
                if page.unfolded.contains(key) {
                    let many = page.shown(key, FIRST);
                    let rows: Vec<Div> = (waiting.iter().take(many))
                        .map(|entry| single(page, entry, true, cx).py(px(8.0)))
                        .collect();
                    let again = key.clone();
                    let left = waiting.len().saturating_sub(many);
                    let foot = more(format!("offline.more.{key}"), left, cx, move |page, cx| {
                        page.reveal(&again, cx);
                    });
                    div()
                        .child(head)
                        .child(div().mt(px(12.0)).pl(px(18.0)).children(rows).children(foot))
                } else {
                    head
                }
            }
        };
        out = out.child(panel().p(px(16.0)).child(inner));
    }
    let left = cards.len().saturating_sub(shown);
    out.children(more("offline.more".into(), left, cx, |page, cx| page.reveal("", cx)))
}
