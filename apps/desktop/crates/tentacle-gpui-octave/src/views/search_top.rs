//! Le MEILLEUR RÉSULTAT d'une recherche, en grande carte (façon Apple Music) — `search/TopResultCard.tsx` : la
//! pochette (ronde pour un artiste), le nom en grand, sa sorte et son artiste, le bouton Lecture. Toute la carte mène
//! à sa vue (album, artiste) ; un TITRE se lit. Le bouton lit d'un geste. Rien ne bouge au survol que l'opacité du
//! voile du bouton et la teinte du fond (règles GPU).

use gpui::{AnyElement, App, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonVariant, TitleSize, title};
use tentacle_gpui_kit::icons::Icon;
use tentacle_gpui_kit::theme;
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

/// Le meilleur résultat (`.pan`) : sa pochette, son nom en grand, sa nature, « Écouter ».
pub fn card(top: &Top, side: &[Track], context: &str, cx: &mut App) -> AnyElement {
    let p = theme::palette();
    let face = face(top);
    let art = {
        let artwork = Artwork::new("octave-search-top-art", face.art.as_deref(), px(170.0))
            .label(face.title.clone())
            .eager();
        let artwork = if face.round {
            artwork.round().artist()
        } else {
            artwork.radius(oc::RADIUS_ART)
        };
        artwork.render(cx).shadow(oc::shadow_art())
    };
    let mut said = face.kind.clone();
    if !face.subtitle.is_empty() {
        said.push_str(", ");
        said.push_str(&face.subtitle);
    }
    let (played, side_played, played_from) = (top.clone(), side.to_vec(), context.to_owned());
    let button = Button::new("octave-search-top-play", t!("mueOctave:listen"))
        .variant(ButtonVariant::Play)
        .icon(Icon::PlayFill)
        .title(t!("music:search.playTop", title = face.title.clone()))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            play(&played, &side_played, &played_from, cx);
        });
    // Un TITRE en meilleur résultat a son menu (ajouter à une playlist…).
    let menu = match top {
        Top::Track(track) => Some(div().absolute().top(px(14.0)).right(px(14.0)).child(
            crate::components::track_menu::track_menu(
                &SharedString::from("octave-search-top"),
                track,
                true,
                1.0,
                None,
                None,
                cx,
            ),
        )),
        _ => None,
    };
    let (to, played, side_tracks, context) = (face.to.clone(), top.clone(), side.to_vec(), context.to_owned());
    div()
        .id("octave-search-top")
        .relative()
        .children(tentacle_gpui_kit::bench::probe("octave-search-top"))
        .flex()
        .items_center()
        .gap(px(26.0))
        .p(px(22.0))
        .rounded(oc::RADIUS_ART_LG)
        .bg(p.surface_1)
        .hover(move |style| style.bg(p.surface_2))
        .cursor_pointer()
        .child(art)
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(title(face.title.clone(), TitleSize::D2).max_width(px(360.0)).lines(2))
                .child(
                    div()
                        .mt(px(8.0))
                        .mb(px(18.0))
                        .truncate()
                        .text_size(px(15.0))
                        .line_height(px(21.0))
                        .text_color(p.text_secondary)
                        .child(said),
                )
                .child(div().flex().child(button)),
        )
        .children(menu)
        .on_click(move |_, _, cx| match &to {
            Some(to) => route::navigate(to.as_str(), cx),
            None => play(&played, &side_tracks, &context, cx),
        })
        .into_any_element()
}
