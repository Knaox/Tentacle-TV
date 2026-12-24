//! LA PLACE, dite simplement : ce que prennent les titres, ce qui arrive encore, ce qui reste libre. Et ce qu'on
//! récupérerait tout de suite : les titres déjà vus.
use gpui::{Context, Div, div, prelude::*, px, relative};
use tentacle_gpui_kit::components::{Button, ButtonSize, panel};
use tentacle_gpui_kit::theme::{self, WEIGHT_650};
use tentacle_gpui_kit::{Icon, bench, t};

use super::Shelf;
use super::model::Model;
use crate::pages::words::size;

/// Les parts de la jauge : ce qui est là, ce qui arrive. La vraie proportion ; un rien se voit quand même. PUR.
pub fn shares(used: i64, coming: i64, free: Option<i64>) -> (f32, f32) {
    let Some(free) = free else {
        return (if used > 0 { 1.0 } else { 0.0 }, 0.0);
    };
    let (used, free) = (used.max(0) as f64, free.max(0) as f64);
    let coming = (coming.max(0) as f64).min(free);
    let whole = (used + free).max(1.0);
    let seen = |part: f64| {
        if part > 0.0 {
            ((part / whole) as f32).max(0.008)
        } else {
            0.0
        }
    };
    (seen(used), seen(coming).min(1.0 - seen(used)))
}

pub fn strip(model: &Model, used: Option<i64>, free: Option<i64>, cx: &mut Context<Shelf>) -> Div {
    let p = theme::palette();
    let used = used.unwrap_or(0).max(0);
    let (here, coming) = shares(used, model.to_come, free);
    let short = free.map(|free| model.to_come - free).filter(|missing| *missing > 0);
    let line = |text: String, ink: gpui::Rgba| div().text_color(ink).child(text);
    let note = match (short, model.to_come) {
        (Some(missing), _) => Some(line(
            t!("mueDownloads:tooShort", size = size(missing)),
            p.status_error_fg,
        )),
        (None, 0) => None,
        (None, coming) => Some(line(t!("mueDownloads:toCome", size = size(coming)), p.text_tertiary)),
    };
    let watched = (!model.watched.is_empty()).then(|| {
        Button::new(
            "offline.watched",
            t!(
                "mueDownloads:watchedRoom",
                count = model.watched.len(),
                size = size(model.watched_size)
            ),
        )
        .size(ButtonSize::Small)
        .icon(Icon::Checks)
        .on_click(cx.listener(|shelf, _, _, cx| shelf.pick_watched(cx)))
    });
    let bar = |share: f32, alpha: f32| {
        let ink = gpui::Rgba { a: alpha, ..p.accent };
        div().h_full().flex_none().w(relative(share)).bg(ink)
    };
    panel()
        .relative()
        .children(bench::probe("offline.space"))
        .px(px(22.0))
        .py(px(18.0))
        .text_size(px(15.0))
        .line_height(px(22.0))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_baseline()
                .gap_x(px(12.0))
                .child(
                    div()
                        .font_weight(WEIGHT_650)
                        .text_color(p.text_primary)
                        .child(t!("mueDetail:usedForTitles", size = size(used))),
                )
                .children(note)
                .children(
                    free.map(|free| line(t!("mueDetail:freeSpace", size = size(free)), p.text_secondary).ml_auto()),
                ),
        )
        .child(
            div()
                .mt(px(12.0))
                .h(px(10.0))
                .flex()
                .rounded(theme::RADIUS_PILL)
                .overflow_hidden()
                .bg(p.gauge_track)
                .when(here > 0.0, |track| {
                    track.child(bar(here, 1.0).rounded_l(px(5.0)).min_w(px(10.0)))
                })
                .when(coming > 0.0, |track| track.child(bar(coming, 0.38))),
        )
        .children(watched.map(|watched| div().mt(px(14.0)).flex().child(watched)))
}

#[cfg(test)]
mod tests {
    use super::shares;

    #[test]
    fn the_bar_is_the_true_share_and_a_trifle_is_still_seen() {
        assert_eq!(shares(25, 0, Some(75)), (0.25, 0.0));
        assert_eq!(shares(25, 50, Some(75)), (0.25, 0.5));
        assert_eq!(shares(1, 0, Some(1_000_000)).0, 0.008);
        // Plus à venir que de place : la jauge s'arrête à son bout.
        let (here, coming) = shares(50, 900, Some(50));
        assert!(here + coming <= 1.0);
        assert_eq!(shares(10, 5, None), (1.0, 0.0));
        assert_eq!(shares(0, 0, Some(9)), (0.0, 0.0));
    }
}
