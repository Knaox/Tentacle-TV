//! Les cartes d'Octave — `components/Cards.tsx` : la pochette (carrée, `--oc-radius-art`, ombre
//! `--oc-shadow-art` ; ronde pour un artiste), le titre et sa ligne. Au survol, la pochette grandit
//! (`--card-hover-scale`, 220 ms `--ease-out`) et le bouton Lecture monte en fondu (44 px, en bas à
//! droite, le dégradé du logo). La grille : `repeat(auto-fill, minmax(10rem, 1fr))`, `gap-1`.

use std::time::Duration;

use gpui::{AnyElement, App, Div, Entity, Pixels, SharedString, Window, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{route, t};

use super::artwork::Artwork;
use super::collection_menu;
use super::collection_subject::Subject;
use super::hover::{HoverTrack, eased};
use crate::data::models::{Album, Artist, Playlist};
use crate::data::{known, pending_totals};
use crate::paths;
use crate::player::actions;
use crate::theme as oc;

/// Une grille de pochettes (`repeat(auto-fill, minmax(190px, 1fr))`, 18 d'écart, 26 entre deux rangées).
const CARD_MIN: f32 = 176.0;
pub const CARD_GAP: f32 = 18.0;
const ROW_GAP: f32 = 26.0;

/// Une carte à montrer.
#[derive(Clone)]
pub enum CardItem {
    Album(Album),
    Artist(Artist),
    Playlist(Playlist),
}

impl CardItem {
    fn key(&self) -> String {
        match self {
            Self::Album(album) => album.key.clone(),
            Self::Artist(artist) => artist.key.clone(),
            Self::Playlist(playlist) => playlist.jellyfin_id.clone(),
        }
    }
}

/// Le nombre de colonnes et la largeur d'une carte pour une grille de `width` points.
pub fn columns_for(width: f32) -> (usize, f32) {
    if width <= 0.0 {
        return (1, CARD_MIN);
    }
    let columns = (((width + CARD_GAP) / (CARD_MIN + CARD_GAP)).floor() as usize).max(1);
    let card = (width - CARD_GAP * (columns as f32 - 1.0)) / columns as f32;
    (columns, card)
}

/// Le bouton Lecture d'une carte (`PlayOverlay`) : 44 px, `bottom-2 right-2`, monté de 6 px au repos.
fn play_overlay(id: SharedString, amount: f32, item: &CardItem) -> Option<gpui::Stateful<Div>> {
    let p = theme::palette();
    let rise = (theme::ease_out())(amount);
    let target = match item {
        CardItem::Album(album) => album.jellyfin_id.clone().map(|id| ("album", id)),
        CardItem::Playlist(playlist) => Some(("playlist", playlist.jellyfin_id.clone())),
        CardItem::Artist(_) => None,
    };
    let (kind, target) = target?;
    let button = div()
        .id(id)
        .absolute()
        .right_2()
        .bottom(px(8.0 - 6.0 * (1.0 - rise)))
        .flex()
        .size_11()
        .items_center()
        .justify_center()
        .rounded_full()
        .bg(theme::cta_brand_gradient())
        .shadow(oc::shadow_play())
        .opacity(amount)
        .cursor_pointer()
        .child(div().ml(px(2.0)).child(icon(Icon::PlayFill, px(20.0), p.cta_brand_fg)))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            actions::play_collection(kind, &target, cx);
        });
    Some(button)
}

/// Une carte de la grille, de `width` points ; `hover` : la vue qui tient le survol.
pub fn card<V: 'static>(
    item: &CardItem,
    width: Pixels,
    track: &HoverTrack,
    owner: &Entity<V>,
    field: fn(&mut V) -> &mut HoverTrack,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let p = theme::palette();
    let key = SharedString::from(format!("octave-card-{}", item.key()));
    let art_side = width;
    let grow = eased(track.amount(&key, theme::DURATION_CARD, window));
    let lift = track.amount(&key, Duration::from_millis(200), window);
    // `transform: scale(--card-hover-scale)` : la pochette grandit SANS déplacer la carte (marges négatives).
    let extra = art_side * ((theme::CARD_HOVER_SCALE - 1.0) * grow) / 2.0;
    let mosaic = match item {
        CardItem::Playlist(playlist) => Some(playlist.cover_urls()),
        _ => None,
    };
    let (url, title, subtitle, round, label) = match item {
        CardItem::Album(album) => {
            let year = album.year.map(|year| format!("{} · ", year as i64)).unwrap_or_default();
            (
                album.artwork_url.clone(),
                album.title.clone(),
                format!("{year}{}", album.artist_line()),
                false,
                album.title.clone(),
            )
        }
        CardItem::Artist(artist) => (
            artist.image_url.clone(),
            artist.name.clone(),
            t!("music:artist.kicker"),
            true,
            artist.name.clone(),
        ),
        CardItem::Playlist(playlist) => (
            playlist.cover_urls().into_iter().next(),
            playlist.name.clone(),
            t!(
                "music:count.tracks",
                count = pending_totals::total(&playlist.jellyfin_id, playlist.track_count, cx)
            ),
            false,
            playlist.name.clone(),
        ),
    };
    let mut art = Artwork::new(
        SharedString::from(format!("{key}-art")),
        url.as_deref(),
        art_side + extra * 2.0,
    )
    .decoded_at(art_side)
    .label(label);
    art = if round {
        art.round().artist()
    } else {
        art.radius(oc::RADIUS_ART)
    };
    let art = div()
        .relative()
        .m(-extra)
        .rounded(if round { theme::RADIUS_PILL } else { oc::RADIUS_ART })
        .shadow(oc::shadow_art())
        .child(match &mosaic {
            Some(urls) => super::artwork::playlist_artwork(
                &format!("{key}-art"),
                urls,
                art_side + extra * 2.0,
                art_side,
                oc::RADIUS_ART,
                &title,
                cx,
            ),
            None => art.render(cx),
        })
        .children(play_overlay(SharedString::from(format!("{key}-play")), lift, item));
    let text = div()
        .min_w_0()
        .when(round, |text| text.flex().flex_col().items_center())
        .child(
            div()
                .w_full()
                .truncate()
                .text_size(px(15.0))
                .line_height(px(20.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .when(round, |line| line.flex().justify_center())
                .child(title),
        )
        .child(
            div()
                .w_full()
                .truncate()
                .text_size(px(13.0))
                .line_height(px(20.0))
                .text_color(p.text_tertiary)
                .when(round, |line| line.flex().justify_center())
                .child(subtitle),
        );
    let (owner, hover_key) = (owner.downgrade(), key.clone());
    let destination = match item {
        CardItem::Album(album) => match &album.opens {
            Some(to) => Some((to.clone(), None)),
            None => album.target().map(|id| (paths::album(&id), Some((id, album.clone())))),
        },
        CardItem::Artist(artist) => artist.target().map(|id| (paths::artist(&id), None)),
        CardItem::Playlist(playlist) => Some((paths::playlist(&playlist.jellyfin_id), None)),
    };
    // Le menu de la carte (`CardMenuFrame`) : « … » sous la pochette, en bas à droite, révélé au survol ; le clic
    // droit l'ouvre aussi. Rien pour un mix, ni si le menu n'a rien à offrir.
    let subject = Subject::of_card(item);
    let menu = subject
        .as_ref()
        .and_then(|subject| collection_menu::collection_menu("card", subject, 36.0, Some(lift), cx));
    let menu_key = subject
        .as_ref()
        .filter(|_| menu.is_some())
        .map(|subject| collection_menu::key_of("card", subject));
    let aimed = destination.as_ref().map(|(to, _)| to.clone());
    let whole = SharedString::from(format!("{key}-aim"));
    let card = div()
        .id(key)
        .relative()
        .flex()
        .flex_col()
        .gap(px(10.0))
        .w(width)
        .min_w_0()
        .child(art)
        .child(text)
        .children(menu.map(|menu| div().absolute().bottom(px(2.0)).right(px(-6.0)).child(menu)))
        .when_some(menu_key, |card, key| {
            card.on_mouse_down(gpui::MouseButton::Right, move |_, _, cx| {
                cx.stop_propagation();
                collection_menu::open(key.clone(), cx);
            })
        })
        .on_hover(move |hovered, _, cx| {
            let _ = owner.update(cx, |view, cx| {
                if field(view).set(&hover_key, *hovered) {
                    cx.notify();
                }
            });
        })
        // Au banc seulement : le repère dit où mène la carte (`find` « octave-card| »).
        .children(
            destination
                .as_ref()
                .and_then(|(to, _)| tentacle_gpui_kit::bench::probe(format!("octave-card|{to}"))),
        )
        .when_some(destination, |card, (to, preview)| {
            card.cursor_pointer().on_click(move |_, _, cx| {
                if let Some((id, album)) = &preview {
                    known::remember_album(id, album, cx);
                }
                route::navigate(to.as_str(), cx);
            })
        });
    // Visée, sa page se prépare : au clic, elle est là.
    let line = div().id(whole).child(card);
    match aimed {
        Some(to) => route::aimed(line, to).into_any_element(),
        None => line.into_any_element(),
    }
}

/// La grille de cartes, à la largeur mesurée de son conteneur (`width`).
pub fn card_grid<V: 'static>(
    items: &[CardItem],
    width: f32,
    track: &HoverTrack,
    owner: &Entity<V>,
    field: fn(&mut V) -> &mut HoverTrack,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let (columns, card_width) = columns_for(width);
    let rows: Vec<Div> = items
        .chunks(columns)
        .map(|row| {
            div().flex().gap(px(CARD_GAP)).children(
                row.iter()
                    .map(|item| card(item, px(card_width), track, owner, field, window, cx)),
            )
        })
        .collect();
    div().flex().flex_col().gap(px(ROW_GAP)).children(rows)
}

#[cfg(test)]
mod tests {
    use super::{CARD_GAP, columns_for};

    #[test]
    fn les_colonnes_suivent_la_largeur_comme_auto_fill() {
        // La page d'une fenêtre de 1440, colonne ouverte : cinq pochettes de front, comme la maquette.
        assert_eq!(columns_for(1132.0).0, 5);
        assert_eq!(columns_for(159.0).0, 1);
        let (columns, card) = columns_for(1000.0);
        assert!((card * columns as f32 + CARD_GAP * (columns as f32 - 1.0) - 1000.0).abs() < 0.01);
    }
}
