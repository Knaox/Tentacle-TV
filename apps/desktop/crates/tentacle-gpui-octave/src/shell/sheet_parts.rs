//! Les morceaux du lecteur « En cours » (`NowPlayingSheet.tsx`) : l'en-tête, le bloc du titre et ses gestes
//! (cœur, ajout rapide, « … »), les pastilles (d'où vient le titre, sa qualité), et la rangée du bas (transition
//! douce, arrêt, volume). Tout est posé sur la PAGE : les jetons du thème, clair compris (F-3).

use gpui::{AnyElement, App, Div, SharedString, div, prelude::*, px, relative};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{components, route, t};

use super::range::{Fill, range};
use super::transport::round_button;
use crate::components::{display, eyebrow};
use crate::data::models::{AudioFormat, Track};
use crate::paths;
use crate::player::actions;
use crate::theme as oc;

/// « ⌄ » (fermer) et « EN COURS » ; à droite, la place du bouton du téléphone (`h-11 w-11`).
pub fn head() -> Div {
    let p = oc::palette().base;
    div()
        .relative()
        .flex()
        .items_center()
        .justify_between()
        .child(
            div()
                .id("octave-sheet-close")
                .relative()
                .children(tentacle_gpui_kit::bench::probe("octave-sheet-close"))
                .flex()
                .size_11()
                .items_center()
                .justify_center()
                .rounded_full()
                .bg(p.fill_soft)
                .cursor_pointer()
                .hover(move |style| style.bg(p.fill_strong))
                .tooltip(components::tip(t!("music:player.close")))
                .child(icon(Icon::CaretDown, px(24.0), p.text_primary))
                .on_click(|_, _, cx| super::now_playing_sheet::close(cx)),
        )
        .child(eyebrow(t!("music:shell.nowPlaying")))
        .child(div().size_11())
}

/// Un lien discret du bloc du titre (album, artiste) : il ferme le lecteur et ouvre sa page.
fn link(id: SharedString, label: String, to: Option<String>) -> AnyElement {
    let Some(to) = to else {
        return div().child(label).into_any_element();
    };
    div()
        .id(id)
        .cursor_pointer()
        .hover(|style| style.underline())
        .child(label)
        .on_click(move |_, _, cx| {
            super::now_playing_sheet::close(cx);
            route::navigate(to.as_str(), cx);
        })
        .into_any_element()
}

/// L'album, le titre en grand, les artistes (`AlbumLink`, `ArtistLinks`) ; à droite le cœur, l'ajout rapide et
/// le menu du titre (`h-11 w-11`).
pub fn titles(track: &Track, cx: &mut App) -> Div {
    let p = oc::palette().base;
    let menu = SharedString::from("octave-sheet-now");
    let album = track.album.as_ref().map(|album| {
        div().truncate().text_sm().text_color(p.text_tertiary).child(link(
            "octave-sheet-album".into(),
            album.title.clone(),
            album.jellyfin_id.as_deref().map(paths::album),
        ))
    });
    let mut artists = div()
        .mt_2()
        .flex()
        .min_w_0()
        .overflow_hidden()
        .text_lg()
        .text_color(p.text_secondary);
    for (index, artist) in track.artists.iter().enumerate() {
        if index > 0 {
            artists = artists.child(", ");
        }
        artists = artists.child(link(
            SharedString::from(format!("octave-sheet-artist-{index}")),
            artist.name.clone(),
            artist.jellyfin_id.as_deref().map(paths::artist),
        ));
    }
    div()
        .flex()
        .items_start()
        .gap_3()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .children(album)
                .child(display(track.title.clone(), 48.0).mt_1().line_height(relative(1.0)))
                .child(artists),
        )
        .child(super::now_playing::heart(track, cx).size_11())
        .children(crate::components::quick_add::quick_add(&menu, track, cx).map(|button| button.size_11()))
        .child(
            div()
                .flex()
                .size_11()
                .items_center()
                .justify_center()
                .child(crate::components::track_menu::track_menu(
                    &menu, track, true, 1.0, None, cx,
                )),
        )
}

/// Une pastille (`h-[22px] rounded-chip bg-fill-soft px-2 text-[11px] font-semibold`) : son icône, son mot.
fn chip(glyph: Icon, label: String, ink: gpui::Rgba) -> Div {
    div()
        .flex()
        .flex_none()
        .h(px(22.0))
        .items_center()
        .gap_1()
        .rounded(theme::RADIUS_SM)
        .bg(oc::palette().base.fill_soft)
        .px_2()
        .text_size(px(11.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(ink)
        .child(icon(glyph, px(12.0), ink))
        .child(label)
}

/// D'où vient le titre (`AvailabilityMark variant="chip" showLibrary`), sa qualité en entier (`FormatBadge`),
/// et « Depuis cet appareil » quand la copie gardée joue (`FromDeviceMark`).
pub fn chips(track: &Track, format: Option<&AudioFormat>, from_device: bool) -> Div {
    let oc = oc::palette();
    let p = oc.base;
    let availability = match track.availability.as_str() {
        "library" => Some((Icon::Books, p.status_success_fg)),
        "cache" => Some((Icon::Lightning, oc.accent)),
        "pending" => Some((Icon::Clock, p.status_warning_fg)),
        "remote" => Some((Icon::Cloud, p.text_tertiary)),
        _ => None,
    };
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_2()
        .children(availability.map(|(glyph, ink)| {
            let label = t!(&format!("music:availability.{}", track.availability));
            chip(glyph, label, ink)
        }))
        .children(format.and_then(super::format_badge::full_badge))
        .children(from_device.then(|| {
            chip(
                Icon::DownloadSimpleFill,
                t!("musicOffline:player.fromDevice"),
                p.status_success_fg,
            )
        }))
}

/// La rangée du bas : la transition douce, l'arrêt, le muet et le volume (`w-40`).
pub fn lower(volume: f64, muted: bool, cx: &mut App) -> Div {
    let shown = if muted { 0.0 } else { volume };
    let speaker = if shown == 0.0 {
        Icon::SpeakerX
    } else if shown < 0.5 {
        Icon::SpeakerLow
    } else {
        Icon::SpeakerHigh
    };
    let mute_tip = t!(if muted {
        "music:player.unmute"
    } else {
        "music:player.mute"
    });
    div()
        .flex()
        .items_center()
        .justify_center()
        .gap_3()
        .child(super::crossfade_chip::crossfade_chip(true, cx))
        .child(
            round_button(
                "octave-sheet-stop",
                Icon::SquareFill,
                14.0,
                false,
                true,
                t!("music:player.stop"),
            )
            .size_11()
            .on_click(|_, _, cx| actions::simple("clear", cx)),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap_1()
                .child(
                    round_button("octave-sheet-mute", speaker, 18.0, false, true, mute_tip)
                        .on_click(|_, _, cx| actions::simple("toggleMute", cx)),
                )
                .child(div().w(px(160.0)).child(range(
                    "octave-sheet-volume",
                    Fill::Volume,
                    shown as f32,
                    false,
                    |at, _, cx| actions::set_volume(f64::from(at), cx),
                ))),
        )
}
