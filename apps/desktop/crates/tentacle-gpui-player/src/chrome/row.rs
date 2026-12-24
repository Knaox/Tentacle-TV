//! La RANGÉE des commandes (`.play .ft .flex`) : les ronds de gauche, le temps et le nom du chapitre,
//! puis les ronds de droite. Et le texte de chaque infobulle.

use gpui::{Div, IntoElement, ParentElement, SharedString, Styled, div, px};
use tentacle_gpui_kit::theme::WEIGHT_650;
use tentacle_gpui_kit::{Icon, bench, t};

use super::format::format_duration;
use super::tokens::{ROUND_GAP, ROW_GAP, fg, fg_3, tabular_nums};

/// Un groupe de ronds.
pub fn group() -> Div {
    div().flex_none().flex().items_center().gap(ROUND_GAP)
}

/// La rangée, sous la barre.
pub fn row() -> Div {
    div().w_full().mt(ROW_GAP).flex().items_center().gap(ROUND_GAP)
}

/// « 3:19 / 12:14 », puis le chapitre où l'on est : c'est lui qui se coupe quand la place manque.
pub fn time(position: f64, duration: f64, chapter: Option<SharedString>, opacity: f32) -> impl IntoElement {
    div()
        .min_w_0()
        .flex_1()
        .ml(px(10.0))
        .flex()
        .items_center()
        .gap(px(8.0))
        .text_size(px(15.0))
        .line_height(px(22.0))
        .whitespace_nowrap()
        .opacity(opacity)
        .child(
            div()
                .relative()
                .flex_none()
                .font_weight(WEIGHT_650)
                .font_features(tabular_nums())
                .text_color(fg())
                .child(format!("{} / {}", format_duration(position), format_duration(duration)))
                .children(bench::probe("player.time")),
        )
        .children(chapter.map(|name| {
            div()
                .relative()
                .min_w_0()
                .truncate()
                .text_color(fg_3())
                .child(name)
                .children(bench::probe("player.chapter"))
        }))
}

/// Le glyphe du volume : coupé, puis une, deux ou trois ondes (≤ 33, ≤ 66, au-delà).
pub fn volume_icon(volume: f64, muted: bool) -> Icon {
    let percent = volume * 100.0;
    if muted || percent <= 0.0 {
        Icon::SpeakerX
    } else if percent <= 33.0 {
        Icon::SpeakerNone
    } else if percent <= 66.0 {
        Icon::SpeakerLow
    } else {
        Icon::SpeakerHigh
    }
}

/// Les infobulles de la rangée.
pub struct Tips;

impl Tips {
    pub fn seek_back() -> SharedString {
        t!("player:seekBackBy", seconds = 10).into()
    }
    pub fn seek_forward() -> SharedString {
        t!("player:seekForwardBy", seconds = 30).into()
    }
    pub fn previous() -> SharedString {
        format!("{} (P)", t!("player:previousEpisodeLabel")).into()
    }
    pub fn next() -> SharedString {
        format!("{} (N)", t!("player:nextEpisodeLabel")).into()
    }
    pub fn mute(muted: bool) -> SharedString {
        if muted { t!("player:unmute") } else { t!("player:mute") }.into()
    }
    pub fn speed() -> SharedString {
        t!("player:speed").into()
    }
    pub fn episodes() -> SharedString {
        t!("player:episodes").into()
    }
    pub fn tracks() -> SharedString {
        t!("player:panels.tracksTitle").into()
    }
    pub fn quality() -> SharedString {
        t!("player:panels.quality").into()
    }
    pub fn chat() -> SharedString {
        t!("watchTogether:chatTitle").into()
    }
    pub fn reduce() -> SharedString {
        format!("{} (I)", t!("player:pip.reduce")).into()
    }
    pub fn fullscreen(fullscreen: bool) -> SharedString {
        let label = if fullscreen {
            t!("player:exitFullscreen")
        } else {
            t!("player:fullscreen")
        };
        format!("{label} (F)").into()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_volume_glyph_has_four_states() {
        assert_eq!(volume_icon(0.8, true), Icon::SpeakerX);
        assert_eq!(volume_icon(0.0, false), Icon::SpeakerX);
        assert_eq!(volume_icon(0.33, false), Icon::SpeakerNone);
        assert_eq!(volume_icon(0.5, false), Icon::SpeakerLow);
        assert_eq!(volume_icon(0.9, false), Icon::SpeakerHigh);
    }
}
