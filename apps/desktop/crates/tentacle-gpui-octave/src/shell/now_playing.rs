//! Le titre en cours dans la barre de lecture : la pochette (56 px, vers l'écoute), le titre (vers son album),
//! ses artistes (ou l'échec, ou « Lecture dans un instant… »), et ses gestes.

use std::cell::Cell;
use std::rc::Rc;

use gpui::{Bounds, Pixels, SharedString, canvas, div, prelude::*, px};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::motion::mover::mover;
use tentacle_gpui_kit::{route, t};

use crate::components::artwork::Artwork;
use crate::components::cover_turn::CoverTurn;
use crate::paths;
use crate::theme as oc;
use crate::views::listening_moves;

/// Le côté de la pochette de la barre.
pub(crate) const COVER: Pixels = px(56.0);

/// Le titre en cours : pochette 52 px, titre (vers l'album), artistes · album ; sinon « Rien en cours ».
pub fn now_playing(
    snapshot: &crate::player::state::Snapshot,
    fit: super::dock_fit::DockFit,
    cover: &CoverTurn,
    cx: &mut gpui::App,
) -> gpui::AnyElement {
    let p = oc::palette().base;
    let Some(track) = snapshot.current.clone() else {
        return div()
            .px_2()
            .truncate()
            .text_sm()
            .text_color(p.text_tertiary)
            .child(t!("music:player.nothing"))
            .into_any_element();
    };
    let album = track.album.as_ref().and_then(|album| album.jellyfin_id.clone());
    let line = track.artist_line();
    let subtitle = trouble(snapshot).unwrap_or(line);
    // Où elle est : l'écoute s'ouvre d'elle (`views/listening_moves`).
    let place: Rc<Cell<Option<Bounds<Pixels>>>> = Rc::default();
    let measure = {
        let place = place.clone();
        canvas(move |bounds, _, _| place.set(Some(bounds)), |_, (), _, _| {})
    };
    let art = |id: &'static str, url: Option<&str>| {
        Artwork::new(id, url, COVER)
            .label(track.title.clone())
            .radius(oc::RADIUS_ART)
            .thumb()
            .eager()
    };
    div()
        .flex()
        .min_w_0()
        .items_center()
        .gap_3()
        .child(
            // `.octave-art-open` : la pochette ouvre le lecteur « En cours » ; au survol, un voile et ⤢.
            div()
                .id("octave-dock-art-open")
                .group("octave-dock-art-open")
                .relative()
                .flex_none()
                .rounded(oc::RADIUS_ART)
                .shadow(oc::shadow_art())
                .cursor_pointer()
                .tooltip(tentacle_gpui_kit::components::tip(t!("music:player.open")))
                .child(measure.absolute().inset_0().size_full())
                .children(cover.before().map(|url| {
                    let before = art("octave-dock-art-before", Some(url)).render(cx);
                    div().absolute().inset_0().child(before)
                }))
                .child(mover(
                    cover.key(),
                    art("octave-dock-art", track.artwork_url.as_deref())
                        .over(cover.before().is_some())
                        .render(cx),
                ))
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(oc::RADIUS_ART)
                        .bg(tentacle_gpui_kit::theme::hex_alpha(0x000000, 0.45))
                        .opacity(0.0)
                        .group_hover("octave-dock-art-open", |style| style.opacity(1.0))
                        .child(tentacle_gpui_kit::icons::icon(
                            Icon::ArrowsOutSimple,
                            px(16.0),
                            tentacle_gpui_kit::theme::hex(0xFFFFFF),
                        )),
                )
                .on_click(move |_, _, cx| {
                    if let Some(place) = place.get() {
                        listening_moves::launch_from(place, cx);
                    }
                    route::navigate(paths::LISTENING, cx);
                }),
        )
        .child(
            div()
                .min_w_0()
                .child(
                    div()
                        .id("octave-dock-title")
                        .truncate()
                        .text_size(px(15.0))
                        .line_height(px(20.0))
                        .font_weight(tentacle_gpui_kit::theme::WEIGHT_650)
                        .text_color(p.text_primary)
                        .when_some(album, |title, album| {
                            title
                                .cursor_pointer()
                                .hover(|style| style.underline())
                                .on_click(move |_, _, cx| route::navigate(paths::album(&album), cx))
                        })
                        .child(SharedString::from(track.title.clone())),
                )
                .child(
                    div()
                        .truncate()
                        .text_size(px(13.0))
                        .text_color(if snapshot.error.is_some() {
                            p.status_error_fg
                        } else {
                            p.text_tertiary
                        })
                        .child(subtitle),
                ),
        )
        .when(fit.now_actions, |row| {
            let menu = SharedString::from("octave-dock-now");
            row.child(heart(&track, cx))
                // Le titre EN COURS s'ajoute à une playlist sans quitter le lecteur (`QuickAddButton`).
                .children(
                    fit.quick_add
                        .then(|| crate::components::quick_add::quick_add(&menu, &track, cx))
                        .flatten(),
                )
                .child(crate::components::track_menu::track_menu(
                    &menu, &track, true, 1.0, None, None, cx,
                ))
        })
        .into_any_element()
}

/// Le cœur du titre en cours (`HeartButton` dans le dock, `octave-dock-chip` : 36 px ; sur la feuille « En
/// cours », 44 px) — aux jetons du LIEU.
pub fn heart(track: &crate::data::models::Track, cx: &gpui::App) -> gpui::Stateful<gpui::Div> {
    let night = oc::palette();
    let liked = crate::data::likes::liked(track, cx);
    let tip = t!(if liked {
        "music:track.unlike"
    } else {
        "music:track.like"
    });
    let target = track.clone();
    let p = night.base;
    div()
        .id("octave-dock-heart")
        .group("octave-dock-heart")
        .flex()
        .flex_none()
        .size_9()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .tooltip(tentacle_gpui_kit::components::tip(tip))
        .child({
            let glyph = tentacle_gpui_kit::icons::icon(
                if liked { Icon::HeartFill } else { Icon::Heart },
                px(16.0),
                if liked { night.accent } else { p.text_tertiary },
            );
            if liked {
                glyph
            } else {
                glyph.group_hover("octave-dock-heart", move |style| style.text_color(p.text_primary))
            }
        })
        .on_click(move |_, _, cx| crate::data::likes::toggle(&target, cx))
}

/// Ce qui empêche le titre de jouer, ou le fait attendre.
pub fn trouble(snapshot: &crate::player::state::Snapshot) -> Option<String> {
    match snapshot.error.as_deref() {
        Some("noSource") => Some(t!("music:player.noSource")),
        Some(_) => Some(t!("music:player.engineError")),
        None if snapshot.notice.as_deref() == Some("retrySoon") => Some(t!("music:player.retrySoon")),
        None => None,
    }
}
