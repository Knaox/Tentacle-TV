//! Les morceaux communs des vues d'Octave (`music/octave/components/`).

pub mod add_all;
pub mod artwork;
pub mod availability_mark;
pub mod bytes;
pub mod cards;
pub mod clock;
pub mod collection_header;
pub mod collection_menu;
pub mod collection_subject;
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
pub mod mix_play;
pub mod mood_card;
pub mod quick_add;
pub mod row_drag;
pub mod row_drag_plan;
pub mod select_cell;
pub mod selection;
pub mod shelf_heart;
pub mod suggested_mark;
pub mod track_drag;
pub mod track_list;
pub mod track_menu;
pub mod track_row;
pub mod wave;

use gpui::{Div, div, prelude::*, px, relative};
use tentacle_gpui_kit::theme::{self, FONT_DISPLAY, FONT_TEXT, WEIGHT_650, WEIGHT_SEMIBOLD};

/// `.oc-eyebrow` : petit, espacé (0,06em, non rendu), en capitales, NEUTRE.
pub fn eyebrow(text: impl Into<String>) -> Div {
    let p = theme::palette();
    div()
        .font_family(FONT_TEXT)
        .text_size(px(12.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .line_height(relative(1.2))
        .text_color(p.text_tertiary)
        .child(text.into().to_uppercase())
}

/// `.oc-heading text-xl` : un titre de section (police de titre, 650).
pub fn heading(text: impl Into<String>) -> Div {
    let p = theme::palette();
    div()
        .font_family(FONT_DISPLAY)
        .font_weight(WEIGHT_650)
        .text_size(px(20.0))
        .line_height(px(28.0))
        .text_color(p.text_primary)
        .child(text.into())
}

/// `.oc-display` : le grand titre d'une vue (police de titre, 760, interligne 1).
pub fn display(text: impl Into<String>, size: f32) -> Div {
    let p = theme::palette();
    div()
        .font_family(FONT_DISPLAY)
        .font_weight(gpui::FontWeight(760.0))
        .text_size(px(size))
        .line_height(relative(1.0))
        .text_color(p.text_primary)
        .child(text.into())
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
    parts.join(" · ")
}
