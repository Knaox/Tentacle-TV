//! Les morceaux de l'accueil : le mot d'accueil (choisi par le moteur), les raccourcis des écoutés
//! récemment (`QuickPicks`), une étagère (`Shelf` : titre `.oc-heading text-xl`, action à droite).

use gpui::{AnyElement, App, Div, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};

use crate::components::artwork::Artwork;
use crate::components::playing_bars::playing_bars;
use crate::components::{fade, heading};
use crate::data::models::Track;
use crate::player::{actions, runtime};
use crate::theme as oc;

/// Une étagère (`.sec`) : son titre (et son action), puis son contenu.
pub fn shelf(title: String, action: Option<AnyElement>, content: AnyElement) -> AnyElement {
    shelf_said(title, None, action, content)
}

/// La même, avec une phrase à côté du titre.
pub fn shelf_said(
    title: String,
    said: Option<AnyElement>,
    action: Option<AnyElement>,
    content: AnyElement,
) -> AnyElement {
    div()
        .flex()
        .flex_col()
        .gap(px(18.0))
        .child(
            div()
                .flex()
                .items_baseline()
                .gap(px(14.0))
                .child(heading(title))
                .children(said)
                .child(div().flex_1())
                .children(action),
        )
        .child(content)
        .into_any_element()
}

/// `TILE_MIN_PX`, `TILE_GAP_PX`, `MAX_COLUMNS`, `ROWS` de `QuickPicks.tsx`.
const TILE_MIN: f32 = 240.0;
const TILE_GAP: f32 = 12.0;

/// Le nombre de tuiles montrées (`quickPickCount`) : des rangées pleines, deux au plus.
fn quick_pick_count(available: usize, columns: usize) -> usize {
    if columns == 0 {
        return 0;
    }
    let shown = available.min(columns * 2);
    if shown >= columns {
        shown - shown % columns
    } else {
        shown
    }
}

/// Les écoutés récemment : des tuiles de 64 px (pochette 56), deux rangées au plus, trois colonnes au plus.
pub fn quick_picks(tracks: &[Track], width: f32, window: &mut gpui::Window, cx: &mut App) -> Div {
    let oc = oc::palette();
    let p = oc.base;
    let inner = width.max(0.0);
    let columns = (((inner + TILE_GAP) / (TILE_MIN + TILE_GAP)).floor() as usize).clamp(1, 3);
    let count = quick_pick_count(tracks.len(), columns);
    let tile_width = (inner - TILE_GAP * (columns as f32 - 1.0)) / columns as f32;
    let (current, playing) = runtime::existing(cx).map_or((None, false), |player| {
        let player = player.read(cx);
        (
            player.snapshot.current.as_ref().map(|track| track.key.clone()),
            player.snapshot.wants_play,
        )
    });
    let all: std::rc::Rc<[Track]> = tracks.to_vec().into();
    let mut tiles: Vec<AnyElement> = Vec::with_capacity(count);
    for (index, track) in tracks.iter().take(count).enumerate() {
        let is_current = current.as_deref() == Some(track.key.as_str());
        let id = SharedString::from(format!("octave-quick-{index}"));
        let list = all.clone();
        // `transition-colors duration-150` (tuile) et `transition-opacity duration-150` (son bouton Lecture).
        let reveal = fade::amount(&id, window, cx);
        let key = id.clone();
        let tile = div()
            .id(id.clone())
            .on_hover(move |hovered, _, cx| fade::hovered(&key, *hovered, cx))
            .flex()
            .w(px(tile_width))
            .h_16()
            .min_w_0()
            .items_center()
            .gap_3()
            .rounded(oc::RADIUS_ART)
            .p_1()
            .pr_2()
            .cursor_pointer()
            .bg(fade::mix(oc.hover, oc.selected, reveal))
            .child(
                div().rounded(oc::RADIUS_ART_SM).shadow(oc::shadow_art()).child(
                    Artwork::new(
                        SharedString::from(format!("{id}-art")),
                        track.artwork_url.as_deref(),
                        px(56.0),
                    )
                    .label(
                        track
                            .album
                            .as_ref()
                            .map_or(track.title.clone(), |album| album.title.clone()),
                    )
                    .thumb()
                    .render(cx),
                ),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(
                        div()
                            .truncate()
                            .text_sm()
                            .line_height(px(20.0))
                            .font_weight(WEIGHT_SEMIBOLD)
                            .text_color(if is_current { oc.accent } else { p.text_primary })
                            .child(track.title.clone()),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_xs()
                            .line_height(px(20.0))
                            .text_color(p.text_tertiary)
                            .child(track.artist_line()),
                    ),
            )
            .child(if is_current && playing {
                playing_bars(format!("{id}-bars"), px(16.0), oc.accent, window, cx).into_any_element()
            } else {
                div()
                    .flex()
                    .size_8()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .rounded_full()
                    .bg(theme::cta_brand_gradient())
                    .opacity(reveal)
                    .child(div().ml(px(2.0)).child(icon(Icon::PlayFill, px(16.0), p.cta_brand_fg)))
                    .into_any_element()
            })
            .on_click(move |_, _, cx| {
                if is_current {
                    actions::simple("toggle", cx);
                } else {
                    actions::play_list(&list, index, Some("home:recent".to_owned()), cx);
                }
            })
            .into_any_element();
        tiles.push(tile);
    }
    let mut rows: Vec<Div> = Vec::new();
    let mut tiles = tiles.into_iter().peekable();
    while tiles.peek().is_some() {
        rows.push(div().flex().gap(px(TILE_GAP)).children(tiles.by_ref().take(columns)));
    }
    div().flex().flex_col().gap(px(TILE_GAP)).children(rows)
}

/// Le mot d'accueil : la phrase choisie par le moteur (`octave.page` › `greeting`), redite pendant
/// la session (`tentacle_octave_greeting`) : un retour à l'accueil ne la change pas. Gardée en CLÉ et en
/// paramètres, traduite au rendu : la langue du compte arrive souvent après la réponse du moteur.
pub mod greeting {
    use gpui::{App, Context, Global};
    use serde_json::{Value, json};
    use tentacle_gpui_kit::{engine, i18n, session};

    use crate::data::door;

    #[derive(Clone)]
    struct Said {
        slot: String,
        key: String,
        name: Option<String>,
        artist: Option<String>,
    }

    struct SaidGlobal(Said);

    impl Global for SaidGlobal {}

    fn text(said: &Said) -> String {
        let mut params = Vec::new();
        if let Some(name) = &said.name {
            params.push(("name", name.clone()));
        }
        if let Some(artist) = &said.artist {
            params.push(("artist", artist.clone()));
        }
        // « Encore debout ? » : le signe reste avec son mot.
        let said = i18n::tr_with(&format!("music:{}", said.key), &params);
        said.replace(" ?", "\u{a0}?").replace(" !", "\u{a0}!")
    }

    /// La phrase de la session, dans la langue de l'interface À CET INSTANT.
    pub fn said(cx: &App) -> Option<String> {
        cx.try_global::<SaidGlobal>().map(|said| text(&said.0))
    }

    /// La question au moteur (`page` › `greeting`) : l'heure, le compte, l'artiste en cours.
    fn question(cx: &App) -> Value {
        let (account, seed) = session::view(cx)
            .map(|view| (view.user_name.clone(), view.user_id.clone()))
            .unwrap_or_default();
        let artist = crate::player::runtime::existing(cx).and_then(|player| {
            let track = player.read(cx).snapshot.current.clone()?;
            track.artists.first().map(|artist| artist.name.clone())
        });
        let now_ms = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map_or(0.0, |elapsed| elapsed.as_millis() as f64);
        json!({ "type": "page", "op": "greeting", "nowMs": now_ms,
            "utcOffsetMinutes": crate::components::clock::offset_minutes(), "accountName": account, "artist": artist, "seed": seed })
    }

    /// La phrase choisie par le moteur, gardée pour la session.
    async fn chosen(client: tentacle_client::Client, ask: Value) -> Option<Said> {
        let told = door::ask(&client, ask).await.ok()?;
        let greeting = told.get("greeting")?;
        let read = |name: &str| greeting.get(name).and_then(Value::as_str).map(str::to_owned);
        Some(Said {
            slot: read("slot")?,
            key: read("key")?,
            name: read("name"),
            artist: read("artist"),
        })
    }

    /// Le même créneau : la phrase déjà dite reste (même si l'artiste est arrivé entre-temps).
    fn keep(chosen: Said, cx: &mut App) {
        let said = match cx.try_global::<SaidGlobal>() {
            Some(said) if said.0.slot == chosen.slot => said.0.clone(),
            _ => chosen,
        };
        cx.set_global(SaidGlobal(said));
    }

    /// Demande la phrase ; la vue est redessinée à la réponse (elle la lit par `said`).
    pub fn ask<V: 'static>(cx: &mut Context<V>) {
        let (client, ask) = (engine::client(cx), question(cx));
        cx.spawn(async move |view, cx| {
            if let Some(chosen) = chosen(client, ask).await {
                let _ = view.update(cx, |_, cx| {
                    keep(chosen, cx);
                    cx.notify();
                });
            }
        })
        .detach();
    }

    /// La phrase D'AVANCE, sans vue (la préparation d'Octave au repos, F-8) : l'accueil la trouve à son
    /// premier rendu.
    pub fn prepare(cx: &mut App) {
        if !engine::is_installed(cx) {
            return;
        }
        let (client, ask) = (engine::client(cx), question(cx));
        cx.spawn(async move |cx| {
            if let Some(chosen) = chosen(client, ask).await {
                cx.update(|cx| keep(chosen, cx));
            }
        })
        .detach();
    }
}
