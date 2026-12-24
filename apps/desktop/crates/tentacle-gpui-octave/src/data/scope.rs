//! Ce qu'Octave OFFRE à cet instant (`octave.modeScope`, la règle du moteur) : en ligne, tout ; hors ligne,
//! la COPIE d'Octave limitée à ce que l'appareil garde (vague 4J, J-7) — le rail n'offre que ses
//! destinations, une page qu'elle ne sert pas mène à l'accueil, rien qui écrive. L'écran ne décide rien :
//! il relit la règle quand la connectivité change, et oublie alors les réponses d'Octave (elles changent
//! de source : le serveur, ou la musique gardée).

use gpui::{App, AppContext, Context, Entity, Global, Subscription};
use serde::Deserialize;
use serde_json::json;
use tentacle_gpui_kit::{connectivity, engine};

use super::door;
use crate::paths::View;

/// Les noms des demandes d'Octave gardées en cache (toutes relues au changement de portée).
const QUERIES: [&str; 11] = [
    "octave.home",
    "octave.playlists",
    "octave.playlist",
    "octave.album",
    "octave.artist",
    "octave.liked",
    "octave.library",
    "octave.mood",
    "octave.moods",
    "octave.externalPlaylist",
    "octave.search",
];

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Told {
    pub offline: bool,
    pub destinations: Vec<String>,
    pub pages: Option<Vec<String>>,
    pub writes: bool,
}

impl Default for Told {
    /// Avant la première réponse : Octave en ligne (le comportement d'avant).
    fn default() -> Self {
        Self {
            offline: false,
            destinations: ["home", "search", "library", "liked", "playlists"]
                .map(str::to_owned)
                .to_vec(),
            pages: None,
            writes: true,
        }
    }
}

/// Ce que les vues observent : la portée a changé.
pub struct ScopeChanged;

#[derive(Default)]
struct Scope {
    told: Told,
    /// L'état de la connectivité pour lequel la règle a été demandée (seul son CHANGEMENT redemande).
    asked_for: Option<bool>,
    tick: Option<Entity<ScopeChanged>>,
    _connectivity: Option<Subscription>,
}

impl Global for Scope {}

fn tick(cx: &mut App) -> Entity<ScopeChanged> {
    if let Some(tick) = cx.default_global::<Scope>().tick.clone() {
        return tick;
    }
    let tick = cx.new(|_| ScopeChanged);
    cx.default_global::<Scope>().tick = Some(tick.clone());
    tick
}

/// À l'installation de la zone : la portée suit la connectivité.
pub fn install(cx: &mut App) {
    let subscription = connectivity::on_change(cx, refresh);
    cx.default_global::<Scope>()._connectivity = Some(subscription);
    refresh(cx);
}

fn refresh(cx: &mut App) {
    if !engine::is_installed(cx) {
        return;
    }
    let now = connectivity::offline(cx);
    let scope = cx.default_global::<Scope>();
    if scope.asked_for == Some(now) {
        return;
    }
    scope.asked_for = Some(now);
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let Ok(told) = door::ask(&client, json!({ "type": "modeScope" })).await else {
            return;
        };
        let Ok(told) = serde_json::from_value::<Told>(told) else {
            return;
        };
        cx.update(|cx| apply(told, cx));
    })
    .detach();
}

fn apply(told: Told, cx: &mut App) {
    if cx.default_global::<Scope>().told == told {
        return;
    }
    cx.default_global::<Scope>().told = told;
    for name in QUERIES {
        engine::invalidate_named(cx, name);
    }
    let tick = tick(cx);
    cx.notify(tick.entity_id());
    cx.refresh_windows();
}

/// La portée à cet instant.
pub fn current(cx: &App) -> Told {
    cx.try_global::<Scope>()
        .map(|scope| scope.told.clone())
        .unwrap_or_default()
}

/// La vue se redessine (et se refait) quand la portée change.
pub fn observe<V: 'static>(
    cx: &mut Context<V>,
    mut on_change: impl FnMut(&mut V, &mut Context<V>) + 'static,
) -> Subscription {
    let tick = tick(cx);
    cx.observe(&tick, move |view, _, cx| on_change(view, cx))
}

/// La page d'une vue, au nom de la règle.
fn page_of(view: &View) -> &'static str {
    match view {
        View::Home | View::Redirect(_) => "home",
        View::Search => "search",
        View::Library => "library",
        View::Liked => "liked",
        View::Playlists => "playlists",
        View::Settings => "settings",
        View::Device => "device",
        View::Listening => "listening",
        View::Playlist(_) => "playlist",
        View::Album(_) => "album",
        View::Artist(_) => "artist",
        View::HomeMix(_) => "homeMix",
        View::Mood(_) => "mood",
        View::ExternalPlaylist(_) => "mix",
    }
}

/// Octave sert-il cette vue maintenant ?
pub fn serves(view: &View, cx: &App) -> bool {
    // Le titre en cours joue déjà : son écran n'a rien à demander.
    if *view == View::Listening {
        return true;
    }
    let page = page_of(view);
    current(cx)
        .pages
        .is_none_or(|pages| pages.iter().any(|served| served == page))
}

/// La destination du rail est-elle offerte ?
pub fn offers(destination: &str, cx: &App) -> bool {
    current(cx).destinations.iter().any(|offered| offered == destination)
}

#[cfg(test)]
mod tests {
    use super::{Told, page_of};
    use crate::paths::View;

    #[test]
    fn chaque_vue_a_son_nom_de_page_et_la_portee_d_avant_offre_tout() {
        assert_eq!(page_of(&View::of("/octave/playlist/p1")), "playlist");
        assert_eq!(page_of(&View::of("/octave/library")), "library");
        assert_eq!(page_of(&View::of("/octave/mix/ext:s:1")), "mix");
        let before = Told::default();
        assert!(!before.offline && before.writes && before.pages.is_none());
        assert_eq!(before.destinations.len(), 5);
    }
}
