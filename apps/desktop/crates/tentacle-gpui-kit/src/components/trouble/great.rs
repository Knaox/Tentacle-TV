//! LA GRANDE SCÈNE, pour qui n'est pas une page : un écran qui prend toute la fenêtre (la mise à jour obligatoire). Le
//! même cadre que « Perdu en mer. », sur le fond de l'app : l'aplat et ses lumières.
use gpui::{AnyElement, App, Div, SharedString, Window, div, prelude::*, px};

use super::{ALONE, Room, Trouble, scene};
use crate::paint::ambient::{self, Backdrop};

/// Ce que dit une grande scène.
pub struct GreatScene {
    pub title: SharedString,
    pub lines: Vec<String>,
    pub actions: Vec<AnyElement>,
    /// Sous les gestes (un avancement).
    pub below: Option<AnyElement>,
}

/// La scène, sur toute la fenêtre.
pub fn great_scene(said: GreatScene, window: &mut Window, cx: &mut App) -> Div {
    let size = window.viewport_size();
    let left = (size.width * 0.09).clamp(px(32.0), px(150.0));
    let room = Room {
        left,
        width: size.width - left,
        height: size.height,
        gap: px(0.0),
        share: ALONE,
    };
    let trouble = Trouble {
        title: said.title,
        lines: said.lines,
        actions: said.actions,
        below: said.below,
        dimmed: false,
    };
    div()
        .absolute()
        .inset_0()
        .overflow_hidden()
        .bg(ambient::ink())
        .children(ambient::layer(Backdrop::Ours, cx))
        .child(scene(trouble, room, window, cx))
}
