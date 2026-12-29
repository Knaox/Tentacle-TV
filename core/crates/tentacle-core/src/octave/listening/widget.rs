//! LES WIDGETS D'OCTAVE — ce qu'ils montrent, dit par le moteur (`octave.widget`), app derrière et JavaScript endormi compris : le
//! titre et ses boutons, les playlists du compte, tout effacer quand il s'en va. Le natif n'a plus qu'à dessiner, ranger ses
//! images et réveiller le système.
//!
//! Rien ne part au fil de la position : seulement quand ce qui se montre change.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::view::artists_of;
use super::{last, names};
use crate::context::CoreContext;
use crate::door::Event;
use crate::octave::door::OctaveEvent;
use crate::octave::net::{self, MusicCall};
use crate::octave::player::artwork_sources::{artwork_sources, shown_artwork};
use crate::octave::queue::peek_next;
use crate::octave::state::OctaveState;

/// Combien de temps après sa fin prévue un titre est encore dit « en cours », et combien une pause garde ses boutons : au-delà,
/// l'app n'est peut-être plus là, et « Lecture » l'ouvre au lieu de lui parler.
const AFTER_THE_END_MS: f64 = 5.0 * 60_000.0;
const PAUSE_KEPT_MS: f64 = 10.0 * 60_000.0;
/// Un titre répété garde sa marque : l'échéance se repousse avant de passer.
const RENEW_BEFORE_MS: f64 = 60_000.0;
/// Des titres sautés à la suite : un seul dessin, une fois posé. Un geste sur le même titre se voit tout de suite.
const SETTLE_MS: u64 = 350;
/// Autant de playlists que le widget en propose au choix, et les quatre images d'une jaquette.
const PLAYLISTS_GIVEN: usize = 20;
const COVER_TILES: usize = 4;

/// Le titre que le widget montre.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveWidgetNow")]
pub struct WidgetNow {
    pub key: String,
    pub title: String,
    pub artist: Option<String>,
    pub playing: bool,
    /// Un suivant existe : sinon le widget n'en propose pas.
    pub has_next: bool,
    /// Ses boutons répondent sans ouvrir l'app pendant ce temps, à compter de maintenant.
    pub held_ms: f64,
    /// Où lire sa pochette, une fois : l'adresse porte un jeton, elle ne s'écrit nulle part.
    pub cover: Option<String>,
}

/// Une playlist du widget.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveWidgetPlaylist")]
pub struct WidgetPlaylist {
    pub id: String,
    pub name: String,
    pub tracks: u32,
    /// Où lire sa jaquette : une image, ou quatre.
    pub covers: Vec<String>,
    /// La même, sans ce qui change à chaque lecture : elle ne se relit que si elle change.
    pub stamp: String,
}

/// Ce que les widgets apprennent.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, TS)]
#[serde(tag = "say", rename_all = "camelCase", rename_all_fields = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveWidgetNews")]
pub enum WidgetNews {
    Now {
        now: WidgetNow,
    },
    /// Rien ne joue plus ici : le titre reste montré, et « Lecture » ouvrira l'app.
    Stopped,
    Playlists {
        list: Vec<WidgetPlaylist>,
    },
    /// Un autre compte, ou plus de compte : rien de lui ne reste.
    Clear,
}

/// Ce que le moteur sait des widgets.
#[derive(Default)]
pub struct WidgetState {
    /// Le dernier titre dit, à quel départ, et jusqu'à quand il est promis (ms de l'horloge).
    told: Option<(WidgetNow, u64, f64)>,
    /// Un dessin attend que ça se pose.
    waiting: bool,
    /// Les playlists déjà données, dans l'ordre du compte : une autre écoutée les réordonne.
    given: Vec<Value>,
}

impl WidgetState {
    /// On a sauté dans le titre : ce qu'il en reste à jouer n'est plus le même.
    pub fn moved(&mut self) {
        self.told = None;
    }
}

pub(super) fn tell(context: &CoreContext, news: WidgetNews) {
    context.events.emit(&Event::Octave(OctaveEvent::Widget { news }));
}

/// Ce que montrerait le widget maintenant, et le numéro du départ de ce titre ; rien : aucun titre.
fn now_of(context: &CoreContext) -> Option<(WidgetNow, u64)> {
    let shown = shown_artwork(context);
    context.read_state(|octave: &OctaveState| {
        let player = &octave.player;
        let current = player.snapshot.current.as_ref()?;
        let artist = artists_of(current);
        let playing = player.snapshot.wants_play && !matches!(player.snapshot.phase, "ended" | "error");
        let duration = player
            .position
            .duration_ms
            .as_ref()
            .and_then(Value::as_f64)
            .unwrap_or(0.0);
        let left = (duration - player.position.position_ms).max(0.0);
        let now = WidgetNow {
            key: current.key().to_owned(),
            title: current.text("title").unwrap_or("").to_owned(),
            artist: (!artist.is_empty()).then_some(artist),
            playing,
            has_next: peek_next(&octave.queue, false, &octave.book).is_some(),
            held_ms: if playing {
                left + AFTER_THE_END_MS
            } else {
                PAUSE_KEPT_MS
            },
            cover: current.text("artworkUrl").and_then(&shown),
        };
        Some((now, player.play_token))
    })
}

/// Ce qui se montre, sans l'échéance ni l'adresse (elle change à chaque lecture).
fn same_face(one: &WidgetNow, two: &WidgetNow) -> bool {
    (&one.key, &one.title, &one.artist, one.playing, one.has_next)
        == (&two.key, &two.title, &two.artist, two.playing, two.has_next)
}

/// Après tout geste qui a touché la file ou le lecteur (jamais au bureau).
pub(super) fn settle(context: &CoreContext) {
    let now_ms = context.now_ms() as f64;
    let face = now_of(context);
    enum Turn {
        Quiet,
        AtOnce,
        Soon,
        Gone,
    }
    let turn = context.with_state(|octave: &mut OctaveState| {
        let state = &mut octave.listening.widget;
        let Some((now, token)) = &face else {
            return if state.told.take().is_some() {
                Turn::Gone
            } else {
                Turn::Quiet
            };
        };
        match &state.told {
            Some((told, launch, until)) if same_face(told, now) && launch == token => {
                if now.playing && now_ms > *until {
                    Turn::AtOnce
                } else {
                    Turn::Quiet
                }
            }
            Some((told, ..)) if told.key == now.key && told.playing != now.playing => Turn::AtOnce,
            _ if std::mem::replace(&mut state.waiting, true) => Turn::Quiet,
            _ => Turn::Soon,
        }
    });
    match turn {
        Turn::Quiet => {}
        Turn::Gone => tell(context, WidgetNews::Stopped),
        Turn::AtOnce => show(context),
        Turn::Soon => {
            let later = context.clone();
            context.timers.after(SETTLE_MS, move || {
                later.with_state(|octave: &mut OctaveState| octave.listening.widget.waiting = false);
                show(&later);
            });
        }
    }
}

fn show(context: &CoreContext) {
    let Some((now, token)) = now_of(context) else { return };
    let until = context.now_ms() as f64 + now.held_ms - AFTER_THE_END_MS + RENEW_BEFORE_MS;
    let another = context.with_state(|octave: &mut OctaveState| {
        let told = &mut octave.listening.widget.told;
        let another = told
            .as_ref()
            .is_none_or(|(told, launch, _)| told.key != now.key || *launch != token);
        *told = Some((now.clone(), token, until));
        another
    });
    tell(context, WidgetNews::Now { now });
    // Un titre de plus : la dernière écoute se note avec lui.
    if another {
        last::note(context);
    }
}

/// Les dernières écoutées devant, le reste dans l'ordre du compte. PUR.
fn recent_first(playlists: &[Value], recent: &[String]) -> Vec<Value> {
    let rank = |one: &Value| {
        let id = one["jellyfinId"].as_str();
        recent
            .iter()
            .position(|known| Some(known.as_str()) == id)
            .unwrap_or(recent.len())
    };
    let mut ordered = playlists.to_vec();
    ordered.sort_by_key(rank);
    ordered
}

/// Les images d'une jaquette, telles que l'app la montre : sa mosaïque (quatre), sinon une seule. PUR.
fn cover_urls(playlist: &Value) -> Vec<String> {
    let mosaic: Vec<String> = playlist["mosaic"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|url| url.as_str().map(str::to_owned))
        .collect();
    let urls = if mosaic.is_empty() {
        playlist["artworkUrl"].as_str().map(str::to_owned).into_iter().collect()
    } else {
        mosaic
    };
    let shown = if urls.len() >= COVER_TILES { COVER_TILES } else { 1 };
    urls.into_iter().take(shown).collect()
}

fn give(context: &CoreContext, playlists: &[Value], recent: &[String]) {
    let list = recent_first(playlists, recent)
        .iter()
        .take(PLAYLISTS_GIVEN)
        .filter_map(|one| {
            let raw = cover_urls(one);
            Some(WidgetPlaylist {
                id: one["jellyfinId"].as_str()?.to_owned(),
                name: one["name"].as_str().unwrap_or("").to_owned(),
                tracks: one["trackCount"]
                    .as_u64()
                    .and_then(|count| u32::try_from(count).ok())
                    .unwrap_or(0),
                stamp: raw.join("|"),
                covers: artwork_sources(context, raw).unwrap_or_default(),
            })
        })
        .collect();
    tell(context, WidgetNews::Playlists { list });
}

/// Les playlists du compte vont sur l'écran d'accueil : Octave est ouvert, ou leur liste a changé.
pub(crate) async fn give_playlists(context: &CoreContext) {
    let Some(Value::Array(playlists)) = net::run(context, MusicCall::Playlists).await.ok() else {
        return;
    };
    names::learn(context, &playlists);
    let Some(kept) = last::claim(context).await else { return };
    give(context, &playlists, &kept.recent);
    context.with_state(|octave: &mut OctaveState| octave.listening.widget.given = playlists);
}

/// Une autre playlist vient d'être lancée : elle passe devant sur l'écran d'accueil.
pub(super) fn give_playlists_again(context: &CoreContext, recent: &[String]) {
    let given = context.read_state(|octave: &OctaveState| octave.listening.widget.given.clone());
    if !given.is_empty() {
        give(context, &given, recent);
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::{cover_urls, recent_first};

    #[test]
    fn the_last_ones_played_then_the_order_of_the_account() {
        let playlists = ["a", "b", "c", "d"].map(|id| json!({ "jellyfinId": id }));
        let order: Vec<String> = recent_first(&playlists, &["c".to_owned(), "gone".to_owned(), "b".to_owned()])
            .iter()
            .map(|one| one["jellyfinId"].as_str().unwrap_or("").to_owned())
            .collect();
        assert_eq!(order, ["c", "b", "a", "d"]);
    }

    #[test]
    fn four_tiles_or_one() {
        let five = json!({ "mosaic": ["1", "2", "3", "4", "5"], "artworkUrl": "x" });
        assert_eq!(cover_urls(&five), ["1", "2", "3", "4"]);
        assert_eq!(cover_urls(&json!({ "mosaic": ["1", "2"], "artworkUrl": "x" })), ["1"]);
        assert_eq!(cover_urls(&json!({ "mosaic": [], "artworkUrl": "x" })), ["x"]);
        assert!(cover_urls(&json!({ "artworkUrl": null })).is_empty());
    }
}
