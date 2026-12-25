//! Les morceaux de l'écoute : les noms sous le titre (artistes, album), un titre à venir en très grand.
use gpui::{AnyElement, App, SharedString, Window, div, prelude::*, px, relative};
use serde_json::json;
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::motion::Tween;
use tentacle_gpui_kit::{route, theme};

use crate::data::models::Track;
use crate::paths;
use crate::player::actions;
use crate::player::state::QueueEntry;
use crate::theme as oc;

/// Un lien discret vers l'album ou l'artiste.
fn link(id: SharedString, label: String, to: Option<String>) -> AnyElement {
    let Some(to) = to else {
        return div().child(label).into_any_element();
    };
    div()
        .id(id)
        .cursor_pointer()
        .hover(|style| style.text_color(oc::palette().accent))
        .child(label)
        .on_click(move |_, _, cx| route::navigate(to.as_str(), cx))
        .into_any_element()
}

/// « Les Phares, Ressac » : chaque nom mène à sa page.
fn credits(track: &Track) -> gpui::Div {
    let mut names: Vec<AnyElement> = Vec::new();
    for (index, artist) in track.artists.iter().enumerate() {
        let to = artist.jellyfin_id.as_deref().map(paths::artist);
        let id = SharedString::from(format!("octave-listening-artist-{index}"));
        names.push(link(id, artist.name.clone(), to));
    }
    if let Some(album) = &track.album {
        let to = album.jellyfin_id.as_deref().map(paths::album);
        names.push(link("octave-listening-album".into(), album.title.clone(), to));
    }
    let mut line = div().flex().flex_wrap().min_w_0();
    for (index, name) in names.into_iter().enumerate() {
        line = line
            .when(index > 0, |line| line.child(div().mr(px(5.0)).child(",")))
            .child(name);
    }
    line.text_size(px(17.0))
        .line_height(px(24.0))
        .text_color(oc::palette().base.text_secondary)
}

/// Le titre en cours, et ses noms.
pub(super) fn words(track: &Track, size: f32, room: f32) -> gpui::Div {
    let name = title(track.title.clone(), TitleSize::D1)
        .points(px(size))
        .max_width(px(room))
        .lines(2);
    div()
        .min_w_0()
        .child(name)
        .child(div().mt(px(6.0)).child(credits(track)))
}

/// Le pas d'une ligne de la suite, en parts de sa taille : ses mots, puis son air.
pub(super) const LINE: f32 = WORDS + AIR;
const WORDS: f32 = 1.08;
const AIR: f32 = 0.36;

/// Ce qu'on voit d'une ligne à son rang ; quand elle avance, sa lumière monte avec elle.
fn light(uid: &str, index: usize, window: &mut Window, cx: &mut App) -> f32 {
    let far = [0.96, 0.62, 0.46, 0.34, 0.26, 0.2];
    let light = far.get(index).copied().unwrap_or(0.16);
    if cx.reduce_motion() {
        return light;
    }
    let key = SharedString::from(format!("octave-next-light-{uid}"));
    let state = window.use_keyed_state(key, cx, |_, _| Tween::at(light));
    let (shown, runs) = state.update(cx, |tween, _| {
        tween.go(light, theme::DURATION_BASE, theme::ease_out());
        (tween.value(theme::ease_out()), tween.is_running())
    });
    if runs {
        window.request_animation_frame();
    }
    shown
}

/// Un titre à venir, en très grand : le prochain se lit, les suivants s'éloignent.
pub(super) fn next_line(entry: &QueueEntry, index: usize, size: f32, window: &mut Window, cx: &mut App) -> AnyElement {
    let p = theme::palette();
    let opacity = light(&entry.uid, index, window, cx);
    let uid = entry.uid.clone();
    let hint = format!("{} — {}", entry.track.title, entry.track.artist_line());
    div()
        .id(SharedString::from(format!("octave-next-{uid}")))
        .flex()
        .items_end()
        .gap(px(14.0))
        .min_w_0()
        .pb(px(size * AIR))
        .opacity(opacity)
        .cursor_pointer()
        .hover(|style| style.opacity(1.0))
        .tooltip(tentacle_gpui_kit::components::tip(hint))
        .child(
            div()
                .min_w_0()
                .truncate()
                .font_family(theme::title_family(px(size)))
                .font_weight(theme::WEIGHT_EXTRABOLD)
                .text_size(px(size))
                .line_height(relative(WORDS))
                .text_color(p.text_primary)
                .child(theme::title_text(entry.track.title.clone())),
        )
        .child(
            div()
                .flex_none()
                .max_w(px(180.0))
                .truncate()
                .pb(px(size * 0.14))
                .text_size(px(15.0))
                .text_color(p.text_secondary)
                .child(entry.track.artist_line()),
        )
        .on_click(move |_, _, cx| actions::queue(json!({ "type": "jumpTo", "uid": uid }), cx))
        .into_any_element()
}
