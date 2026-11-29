//! Le MEILLEUR RÉSULTAT d'une recherche, en grande carte (façon Apple Music) — `search/TopResultCard.tsx` : la
//! pochette (ronde pour un artiste), le nom en grand, sa sorte et son artiste, le bouton Lecture. Toute la carte mène
//! à sa vue (album, artiste) ; un TITRE se lit. Le bouton lit d'un geste. Rien ne bouge au survol que l'opacité du
//! voile du bouton et la teinte du fond (règles GPU).

use gpui::{AnyElement, App, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{route, t};

use crate::components::artwork::Artwork;
use crate::data::models::Track;
use crate::data::search_external::Top;
use crate::paths;
use crate::player::actions;
use crate::theme as oc;

struct Face {
    title: String,
    art: Option<String>,
    kind: String,
    subtitle: String,
    round: bool,
    /// La vue où mène la carte (album, artiste de la bibliothèque) ; `None` : la carte LIT.
    to: Option<String>,
}

fn names(artists: &[crate::data::models::ArtistRef]) -> String {
    artists
        .iter()
        .map(|artist| artist.name.as_str())
        .collect::<Vec<_>>()
        .join(", ")
}

fn face(top: &Top) -> Face {
    match top {
        Top::Track(track) => Face {
            title: track.title.clone(),
            art: track.artwork_url.clone(),
            kind: t!("music:search.kindTrack"),
            subtitle: names(&track.artists),
            round: false,
            to: None,
        },
        Top::Album(album) => Face {
            title: album.title.clone(),
            art: album.artwork_url.clone(),
            kind: match album.kind.as_deref() {
                Some("single") => t!("music:search.kindSingle"),
                Some("ep") => t!("music:search.kindEp"),
                _ => t!("music:search.kindAlbum"),
            },
            subtitle: names(&album.artists),
            round: false,
            to: album.target().as_deref().map(paths::album),
        },
        Top::Artist(artist) => Face {
            title: artist.name.clone(),
            art: artist.image_url.clone(),
            kind: t!("music:search.kindArtist"),
            subtitle: String::new(),
            round: true,
            to: artist.target().as_deref().map(paths::artist),
        },
        Top::Playlist(playlist) => Face {
            title: playlist.title.clone(),
            art: playlist.artwork_url.clone(),
            kind: t!("music:search.kindPlaylist"),
            subtitle: playlist.owner.clone().unwrap_or_default(),
            round: false,
            to: Some(paths::external_playlist(&playlist.key)),
        },
    }
}

/// Lire le meilleur résultat (`useTopPlayback`) : un titre seul, ou les titres montrés à côté de la carte.
fn play(top: &Top, side: &[Track], context: &str, cx: &mut App) {
    match top {
        Top::Track(track) => actions::play_list(std::slice::from_ref(track), 0, Some(format!("{context}:top")), cx),
        _ if !side.is_empty() => actions::play_list(side, 0, Some(format!("{context}:top")), cx),
        _ => {}
    }
}

/// La section « Meilleur résultat ».
pub fn card(top: &Top, side: &[Track], context: &str, cx: &mut App) -> AnyElement {
    let p = theme::palette();
    let face = face(top);
    let art = {
        let artwork = Artwork::new("octave-search-top-art", face.art.as_deref(), px(112.0)).eager();
        let artwork = if face.round { artwork.round().artist() } else { artwork };
        artwork.render(cx).shadow(oc::shadow_art())
    };
    let (to, played, side_tracks, context) = (face.to.clone(), top.clone(), side.to_vec(), context.to_owned());
    let tile = div()
        .id("octave-search-top")
        .group("octave-search-top")
        .relative()
        .flex()
        .flex_col()
        .justify_between()
        .gap_4()
        .min_h(px(240.0))
        .flex_1()
        .rounded(theme::RADIUS_XL)
        .bg(p.fill_subtle)
        .hover(move |style| style.bg(p.fill_medium))
        .p_5()
        .cursor_pointer()
        .child(art)
        .child(
            div()
                .min_w_0()
                .pr_16()
                .child(
                    div()
                        .text_size(px(28.0))
                        .line_height(px(32.0))
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .line_clamp(2)
                        .child(face.title.clone()),
                )
                .child(
                    div()
                        .mt_2()
                        .flex()
                        .items_center()
                        .gap_2()
                        .min_w_0()
                        .text_sm()
                        .text_color(p.text_tertiary)
                        .child(
                            div()
                                .flex_none()
                                .rounded_full()
                                .bg(p.fill_medium)
                                .px(px(10.0))
                                .py(px(2.0))
                                .text_xs()
                                .font_weight(WEIGHT_SEMIBOLD)
                                .text_color(p.text_secondary)
                                .child(face.kind.clone()),
                        )
                        .when(!face.subtitle.is_empty(), |line| {
                            line.child(div().truncate().child(face.subtitle.clone()))
                        }),
                ),
        )
        .child(play_button(top, side, &context))
        // Un TITRE en meilleur résultat a son menu (ajouter à une playlist…), au-dessus de la carte.
        .children(match top {
            Top::Track(track) => Some(div().absolute().top_5().right_5().child(
                crate::components::track_menu::track_menu(
                    &SharedString::from("octave-search-top"),
                    track,
                    true,
                    1.0,
                    None,
                    cx,
                ),
            )),
            _ => None,
        })
        .on_click(move |_, _, cx| match &to {
            Some(to) => route::navigate(to.as_str(), cx),
            None => play(&played, &side_tracks, &context, cx),
        });
    div()
        .flex()
        .flex_col()
        .gap_3()
        .min_w_0()
        .child(
            div()
                .px_2()
                .text_xl()
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .child(t!("music:search.topResult")),
        )
        .child(tile)
        .into_any_element()
}

/// Le bouton Lecture de la carte : 48 px, le dégradé de la marque, posé en bas à droite.
fn play_button(top: &Top, side: &[Track], context: &str) -> impl IntoElement {
    let (played, side, context) = (top.clone(), side.to_vec(), context.to_owned());
    let title = face(top).title;
    div()
        .id(SharedString::from("octave-search-top-play"))
        .group("octave-search-top-play")
        .absolute()
        .bottom_5()
        .right_5()
        .size(px(48.0))
        .flex()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(theme::cta_brand_gradient())
        .shadow(oc::shadow_play())
        .cursor_pointer()
        .tooltip(tentacle_gpui_kit::components::tip(t!(
            "music:search.playTop",
            title = title
        )))
        .child(
            div()
                .absolute()
                .inset_0()
                .rounded_full()
                .bg(theme::hex(0xFFFFFF))
                .opacity(0.0)
                .group_hover("octave-search-top-play", |style| style.opacity(0.12)),
        )
        .child(
            div()
                .ml(px(2.0))
                .child(icon(Icon::PlayFill, px(20.0), oc::here().base.cta_brand_fg)),
        )
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            play(&played, &side, &context, cx);
        })
}
