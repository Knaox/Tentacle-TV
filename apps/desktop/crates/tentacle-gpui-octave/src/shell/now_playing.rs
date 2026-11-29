//! Le titre en cours dans le dock — `shell/NowPlayingInfo.tsx` : la pochette (52 px), le titre (vers
//! son album), artistes · album (ou l'échec, ou « Lecture dans un instant… »), et son cœur.

use gpui::{SharedString, div, prelude::*, px};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::{route, t};

use crate::components::artwork::Artwork;
use crate::paths;
use crate::theme as oc;

/// Le titre en cours : pochette 52 px, titre (vers l'album), artistes · album ; sinon « Rien en cours ».
pub fn now_playing(
    snapshot: &crate::player::state::Snapshot,
    fit: super::dock_fit::DockFit,
    cx: &mut gpui::App,
) -> gpui::AnyElement {
    let p = oc::night().base;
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
    let mut line = track.artist_line();
    if let Some(album) = &track.album {
        line.push_str(" · ");
        line.push_str(&album.title);
    }
    let subtitle = match snapshot.error.as_deref() {
        Some("noSource") => t!("music:player.noSource"),
        Some(_) => t!("music:player.engineError"),
        None if snapshot.notice.as_deref() == Some("retrySoon") => t!("music:player.retrySoon"),
        None => line,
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
                .rounded(oc::RADIUS_ART_SM)
                .shadow(oc::shadow_art())
                .cursor_pointer()
                .tooltip(tentacle_gpui_kit::components::tip(t!("music:player.open")))
                .child(
                    Artwork::new("octave-dock-art", track.artwork_url.as_deref(), px(52.0))
                        .label(track.title.clone())
                        .thumb()
                        .eager()
                        .render(cx),
                )
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded(oc::RADIUS_ART_SM)
                        .bg(tentacle_gpui_kit::theme::hex_alpha(0x000000, 0.45))
                        .opacity(0.0)
                        .group_hover("octave-dock-art-open", |style| style.opacity(1.0))
                        .child(tentacle_gpui_kit::icons::icon(
                            Icon::ArrowsOutSimple,
                            px(16.0),
                            tentacle_gpui_kit::theme::hex(0xFFFFFF),
                        )),
                )
                .on_click(|_, _, cx| {
                    if let Some(player) = crate::player::runtime::existing(cx) {
                        player.update(cx, |player, cx| {
                            player.sheet_open = true;
                            cx.notify();
                        });
                    }
                }),
        )
        .when(fit.now_text, |row| {
            row.child(
                div()
                    .min_w_0()
                    .child(
                        div()
                            .id("octave-dock-title")
                            .truncate()
                            .text_sm()
                            .font_weight(tentacle_gpui_kit::theme::WEIGHT_SEMIBOLD)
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
        })
        .when(fit.now_actions, |row| {
            let menu = SharedString::from("octave-dock-now");
            row.child(heart(&track, cx))
                // Le titre EN COURS s'ajoute à une playlist sans quitter le lecteur (`QuickAddButton`).
                .children(crate::components::quick_add::quick_add(&menu, &track, cx))
                .child(crate::components::track_menu::track_menu(
                    &menu, &track, true, 1.0, None, cx,
                ))
        })
        .into_any_element()
}

/// Le cœur du titre en cours (`HeartButton` dans le dock, `octave-dock-chip` : 36 px ; sur la feuille « En
/// cours », 44 px) — aux jetons du LIEU.
pub(super) fn heart(track: &crate::data::models::Track, cx: &gpui::App) -> gpui::Stateful<gpui::Div> {
    let night = oc::here();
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
