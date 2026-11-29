//! Le menu d'un titre — `components/TrackMenu.tsx` : « … » (32 px), puis le panneau ancré dessous
//! (`w-64 p-1.5`, encre de menu opaque, rayon `--oc-radius-menu`, `--oc-shadow-menu`) : « Lire
//! ensuite », « Ajouter à la file d'attente », puis « Voir l'album », « Voir l'artiste ». Un seul menu
//! ouvert à la fois (état global : la rangée qui le porte peut naître et mourir).

use gpui::{
    Anchor, AnyElement, App, AppContext, Context, Entity, Global, SharedString, Subscription, anchored, deferred, div,
    prelude::*, px,
};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{components, route, t};

use crate::data::models::Track;
use crate::paths;
use crate::player::actions;
use crate::theme as oc;

mod rows;
use rows::{item, picker_rows, stay};

/// Le menu ouvert, et le choix d'une playlist qu'il montre (`picking`) : pour y ajouter, ou pour en retirer.
#[derive(Default)]
struct OpenMenu(Option<SharedString>, Picking);

#[derive(Clone, Copy, Default, PartialEq, Eq)]
pub(super) enum Picking {
    #[default]
    None,
    Add,
    Remove,
}

impl Global for OpenMenu {}

/// Ce que la page observe : un menu s'est ouvert ou fermé.
pub struct MenuChanged;

struct Tick(Entity<MenuChanged>);

impl Global for Tick {}

fn tick(cx: &mut App) -> Entity<MenuChanged> {
    if let Some(tick) = cx.try_global::<Tick>() {
        return tick.0.clone();
    }
    let tick = cx.new(|_| MenuChanged);
    cx.set_global(Tick(tick.clone()));
    tick
}

pub fn observe<V: 'static>(cx: &mut Context<V>) -> Subscription {
    let tick = tick(cx);
    cx.observe(&tick, |_, _, cx| cx.notify())
}

fn set_open(key: Option<SharedString>, cx: &mut App) {
    let open = cx.default_global::<OpenMenu>();
    open.0 = key;
    open.1 = Picking::None;
    let tick = tick(cx);
    cx.notify(tick.entity_id());
}

/// Ferme le menu ouvert ; vrai s'il y en avait un (Échap).
pub fn close_any(cx: &mut App) -> bool {
    let open = cx.try_global::<OpenMenu>().is_some_and(|open| open.0.is_some());
    if open {
        set_open(None, cx);
    }
    open
}

/// Un menu de titre est-il ouvert ?
pub fn any_open(cx: &App) -> bool {
    cx.try_global::<OpenMenu>().is_some_and(|open| open.0.is_some())
}

fn set_picking(picking: Picking, cx: &mut App) {
    cx.default_global::<OpenMenu>().1 = picking;
    let tick = tick(cx);
    cx.notify(tick.entity_id());
}

/// Ouvre le menu « … » de ce groupe directement sur « Ajouter à une playlist » (le « + » sans cible connue).
pub fn open_add_picker(group: &SharedString, cx: &mut App) {
    set_open(Some(SharedString::from(format!("{group}-menu"))), cx);
    set_picking(Picking::Add, cx);
}

fn picking(cx: &App) -> Picking {
    cx.try_global::<OpenMenu>().map_or(Picking::None, |open| open.1)
}

fn is_open(key: &SharedString, cx: &App) -> bool {
    cx.try_global::<OpenMenu>()
        .is_some_and(|open| open.0.as_ref() == Some(key))
}

/// « … » et son menu ; `group` : la rangée (le bouton paraît à son survol, sauf `always`).
/// `reveal` : l'avancée du survol de la rangée (le bouton paraît en fondu, sauf `always`).
/// D'où retirer le titre (une playlist modifiable où il a une entrée) : le geste relit la playlist au serveur.
#[derive(Clone)]
pub struct RemoveFrom {
    pub playlist: String,
    pub name: String,
}

pub fn track_menu(
    group: &SharedString,
    track: &Track,
    always: bool,
    reveal: f32,
    remove: Option<RemoveFrom>,
    cx: &App,
) -> AnyElement {
    let oc = oc::palette();
    let p = oc.base;
    let key = SharedString::from(format!("{group}-menu"));
    let open = is_open(&key, cx);
    let toggle_key = key.clone();
    let trigger = div()
        .id(key.clone())
        .flex()
        .size_8()
        .flex_none()
        .items_center()
        .justify_center()
        .rounded_full()
        .cursor_pointer()
        .tooltip(components::tip(t!("music:track.more", title = track.title.clone())))
        .when(!always && !open, |button| button.opacity(reveal))
        // Le bouton lit les jetons du LIEU (dans le dock : la nuit) ; le menu ouvert, ceux du thème.
        .child(icon(Icon::DotsThreeBold, px(16.0), oc::here().base.text_secondary))
        .on_click(move |_, _, cx| {
            cx.stop_propagation();
            let next = (!is_open(&toggle_key, cx)).then(|| toggle_key.clone());
            set_open(next, cx);
        });
    if !open {
        return trigger.into_any_element();
    }
    let (next, later) = (track.clone(), track.clone());
    let mut rows: Vec<AnyElement> = Vec::new();
    // Dans une playlist qui le permet : le retrait EN TÊTE, à la couleur d'erreur, puis un filet.
    let mode = picking(cx);
    if let Some(from) = remove.filter(|_| mode == Picking::None) {
        let p = oc::palette().base;
        let removed_key = track.key.clone();
        rows.push(
            div()
                .id(SharedString::from(format!("{key}-remove")))
                .flex()
                .w_full()
                .items_center()
                .gap_3()
                .rounded(oc::RADIUS_NAV)
                .px_3()
                .py_2()
                .text_sm()
                .text_color(p.status_error_fg)
                .cursor_pointer()
                .hover(move |style| style.bg(oc::palette().hover))
                .child(icon(Icon::Trash, px(16.0), p.status_error_fg))
                .child(t!("music:playlist.remove"))
                .on_click(move |_, _, cx| {
                    cx.stop_propagation();
                    set_open(None, cx);
                    let keys = vec![removed_key.clone()];
                    crate::data::playlist_removal::remove_tracks(from.playlist.clone(), from.name.clone(), keys, cx);
                })
                .into_any_element(),
        );
        rows.push(div().my_1().h(px(1.0)).bg(p.border_subtle).into_any_element());
    }
    rows.extend([
        item(
            format!("{key}-next"),
            Some(Icon::ArrowLineUp),
            t!("music:track.playNext"),
            move |cx| actions::play_next(std::slice::from_ref(&next), true, cx),
        ),
        item(
            format!("{key}-queue"),
            Some(Icon::ArrowLineDown),
            t!("music:track.addToQueue"),
            move |cx| actions::play_next(std::slice::from_ref(&later), false, cx),
        ),
    ]);
    // « Ajouter à une playlist » : un titre de la bibliothèque, ou de l'extension (il y entre « en attente »).
    if crate::data::likes::can_like(track) {
        rows.push(stay(
            format!("{key}-add"),
            Icon::ListPlus,
            t!("music:playlist.addTo"),
            Some(Icon::CaretRight),
            |cx| set_picking(Picking::Add, cx),
        ));
    }
    if track.jellyfin_id.is_some() {
        // « Retirer d'une playlist » : seulement s'il y a une playlist modifiable où le chercher.
        if !crate::data::playlist_add::editable(cx).is_empty() {
            rows.push(stay(
                format!("{key}-remove-from"),
                Icon::ListDashes,
                t!("music:playlist.removeFrom"),
                Some(Icon::CaretRight),
                |cx| set_picking(Picking::Remove, cx),
            ));
        }
    }
    if let Some(row) = rows::keep_row(&key, track, cx) {
        rows.push(row);
    }
    if mode != Picking::None {
        rows = picker_rows(&key, track, mode, cx);
    }
    let album = track
        .album
        .as_ref()
        .and_then(|album| album.jellyfin_id.clone())
        .filter(|_| mode == Picking::None);
    let artists: Vec<(String, String)> = track
        .artists
        .iter()
        .filter(|_| mode == Picking::None)
        .filter_map(|artist| artist.jellyfin_id.clone().map(|id| (id, artist.name.clone())))
        .collect();
    if album.is_some() || !artists.is_empty() {
        rows.push(div().my_1().h(px(1.0)).bg(p.border_subtle).into_any_element());
    }
    if let Some(id) = album {
        rows.push(item(
            format!("{key}-album"),
            Some(Icon::Disc),
            t!("music:track.goToAlbum"),
            move |cx| route::navigate(paths::album(&id), cx),
        ));
    }
    let several = artists.len() > 1;
    for (index, (id, name)) in artists.into_iter().enumerate() {
        let label = if several {
            t!("octaveShell:track.goToArtistNamed", artist = name)
        } else {
            t!("music:track.goToArtist")
        };
        rows.push(item(
            format!("{key}-artist-{index}"),
            Some(Icon::User),
            label,
            move |cx| route::navigate(paths::artist(&id), cx),
        ));
    }
    let panel = div()
        .id(SharedString::from(format!("{key}-list")))
        .max_h(px(360.0))
        .overflow_y_scroll()
        .w_64()
        .p(px(6.0))
        .flex()
        .flex_col()
        .rounded(theme_radius())
        .bg(oc.ink_menu)
        .shadow(oc::shadow_menu())
        .children(rows);
    end_aligned(SharedString::from(format!("{key}-panel")), trigger, panel)
}

/// Le panneau ancré SOUS son bouton, bord DROIT aligné (`FloatingLayer side="bottom" align="end"`), à 6
/// points ; par-dessus tout, gardé dans la fenêtre ; un appui ailleurs le referme ; il paraît en fondu
/// (`--duration-menu-in`).
fn end_aligned(id: SharedString, trigger: impl IntoElement, panel: impl IntoElement) -> AnyElement {
    let list = div()
        .id(id.clone())
        .occlude()
        .mt(px(6.0))
        .on_mouse_down_out(|_, _, cx| set_open(None, cx))
        .child(panel);
    let list = tentacle_gpui_kit::motion::fade_in(id, list, tentacle_gpui_kit::theme::DURATION_MENU_IN);
    div()
        .relative()
        .flex()
        .flex_col()
        .child(trigger)
        .child(
            div().absolute().right_0().top_full().child(
                deferred(
                    anchored()
                        .anchor(Anchor::TopRight)
                        .snap_to_window_with_margin(px(8.0))
                        .child(list),
                )
                .with_priority(1),
            ),
        )
        .into_any_element()
}

fn theme_radius() -> gpui::Pixels {
    tentacle_gpui_kit::theme::RADIUS_XL
}
