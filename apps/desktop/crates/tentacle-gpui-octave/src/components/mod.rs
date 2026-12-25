//! Les morceaux communs des vues d'Octave (`music/octave/components/`).

pub mod add_all;
pub mod artwork;
pub mod availability_mark;
pub mod bytes;
pub mod cards;
pub mod clock;
pub mod collection_float;
pub mod collection_header;
pub mod collection_menu;
pub mod collection_subject;
pub mod cover_turn;
pub mod empty;
pub mod enrich_toggle;
pub mod fade;
pub mod hover;
pub mod keep_button;
pub mod keep_menu;
pub mod kept_mark;
pub mod kept_size;
pub mod list_arrange;
mod list_sort;
pub mod list_toolbar;
pub mod list_window;
pub mod mix_card;
pub mod mix_play;
pub mod mood_card;
pub mod playing_bars;
pub mod quick_add;
pub mod row_drag;
pub mod row_drag_plan;
pub mod scene;
pub mod select_cell;
pub mod selection;
pub mod shelf_heart;
pub mod sound_wave;
pub mod suggested_mark;
pub mod track_drag;
pub mod track_list;
pub mod track_menu;
pub mod track_row;
pub mod wave;

use gpui::{Div, prelude::*, px};
use tentacle_gpui_kit::components::{Title, TitleSize, cap, title};
use tentacle_gpui_kit::theme;

/// Un petit intertitre, discret (`.cap`).
pub fn eyebrow(text: impl Into<String>) -> Div {
    cap(text.into())
}

/// Le titre d'une rangée (`.d3`).
pub fn heading(text: impl Into<String>) -> Div {
    let p = theme::palette();
    let size = px(27.0);
    gpui::div()
        .font_family(theme::title_family(size))
        .font_weight(theme::WEIGHT_BOLD)
        .text_size(size)
        .line_height(px(29.0))
        .text_color(p.text_primary)
        .child(theme::title_text(text.into()))
}

/// Le grand titre d'une page (`.d1`).
pub fn display(text: impl Into<String>, width: gpui::Pixels) -> Title {
    title(text.into(), TitleSize::D1).max_width(width).lines(2)
}

/// « 12 titres · 47 min » (`useCountAndDuration`).
pub fn count_and_duration(count: usize, duration_ms: Option<f64>) -> String {
    let mut parts = vec![tentacle_gpui_kit::t!("music:count.tracks", count = count)];
    if let Some(ms) = duration_ms.filter(|ms| *ms > 0.0) {
        let minutes_total = (ms / 60_000.0).round() as u64;
        let (hours, minutes) = (minutes_total / 60, minutes_total % 60);
        parts.push(if hours > 0 {
            tentacle_gpui_kit::t!("music:count.hoursMinutes", hours = hours, minutes = minutes)
        } else {
            tentacle_gpui_kit::t!("music:count.minutes", minutes = minutes)
        });
    }
    parts.join(", ")
}
