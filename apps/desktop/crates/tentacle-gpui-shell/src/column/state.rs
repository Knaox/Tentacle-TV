//! Ce que l'appareil garde de la colonne : est-elle REPLIÉE ; et sa liste d'office.
//!
//! **Ma liste et Mes favoris** ont leur place dans la colonne pour qui n'a rien choisi. La barre du haut les
//! tenait hors d'elle d'office, et l'ancien web écrivait ses deux `false` au moindre geste sur une AUTRE
//! page (`usePinnedNav.ts` : tout le document) : un `false` n'y dit donc rien d'un choix. Celui que le
//! moteur écrit ne vient que d'un geste sur cette liste-là. D'où une reprise, une seule fois par appareil ;
//! après elle, le document ne dit plus que des choix, et le moteur seul le lit.
use std::cell::Cell;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use gpui::{App, Window};
use serde_json::{Value, json};
use tentacle_gpui_kit::device;
use tentacle_gpui_kit::motion::spring::{Clock, SLIDE, Sprung};
use tentacle_gpui_kit::page::{COLUMN_THIN, COLUMN_WIDTH};

/// `true` : repliée. Jamais renommée.
const KEY: &str = "tentacle_column_thin";

/// `"1"` : la reprise des deux listes est faite. Jamais renommée.
const LISTS_KEY: &str = "tentacle_column_lists";
/// Le document du moteur (`library/nav_bar/rules.rs` : `PINNED_NAV_KEY`), et les deux listes.
const PINNED_KEY: &str = "tentacle_pinned_nav";
/// Les pages d'extension retirées de la colonne (`extensions/pages/nav.rs`).
const UNPINNED: &str = "pluginsUnpinned";
const LISTS: [&str; 2] = ["watchlist", "favorites"];

/// De même, dans une fenêtre étroite : d'office elle y est repliée. Jamais renommée.
const NARROW_KEY: &str = "tentacle_column_thin_narrow";
/// En dessous de cette largeur, la page a besoin de la place (la maquette).
const NARROW: f32 = 1080.0;

/// Le choix en grande fenêtre, puis en étroite ; et la fenêtre l'est-elle, à cette image ?
static THIN: AtomicBool = AtomicBool::new(false);
static THIN_NARROW: AtomicBool = AtomicBool::new(true);
static IS_NARROW: AtomicBool = AtomicBool::new(false);

/// Le document où chaque liste jamais CHOISIE est dans la colonne ; `every` : toutes (« Réinitialiser »).
/// Le reste du document est gardé. PUR, testé.
fn with_lists(raw: Option<&str>, every: bool) -> String {
    let mut document = raw
        .and_then(|raw| serde_json::from_str::<Value>(raw).ok())
        .filter(Value::is_object)
        .unwrap_or_else(|| json!({}));
    let whole = document.get("libraries").is_some();
    for list in LISTS {
        let retired = document.get(list) == Some(&Value::Bool(false)) && !whole;
        if every || !retired {
            document[list] = Value::Bool(true);
        }
    }
    // Les pages d'extension qu'on avait retirées reviennent aussi (`resetPluginNav`).
    if every && document.get(UNPINNED).is_some() {
        document[UNPINNED] = json!([]);
    }
    document.to_string()
}

/// « Réinitialiser » : les deux listes reviennent, et les pages des extensions.
pub(crate) fn restore_lists(cx: &App) {
    device::set(
        PINNED_KEY,
        &with_lists(device::get(PINNED_KEY, cx).as_deref(), true),
        cx,
    );
}

/// Au lancement, avant la fenêtre et avant toute question au moteur.
pub fn install(cx: &App) {
    if device::get(LISTS_KEY, cx).is_none() {
        device::set(
            PINNED_KEY,
            &with_lists(device::get(PINNED_KEY, cx).as_deref(), false),
            cx,
        );
        device::set(LISTS_KEY, "1", cx);
    }
    THIN.store(device::get(KEY, cx).as_deref() == Some("true"), Ordering::Relaxed);
    THIN_NARROW.store(
        device::get(NARROW_KEY, cx).as_deref() != Some("false"),
        Ordering::Relaxed,
    );
}

/// La racine, avant que rien ne lise la place de la page.
pub(crate) fn fit(window: &gpui::Window) {
    let narrow = window.viewport_size().width < gpui::px(NARROW);
    IS_NARROW.store(narrow, Ordering::Relaxed);
}

/// Le choix qui vaut à cette largeur, et sa clé.
fn slot() -> (&'static AtomicBool, &'static str) {
    if IS_NARROW.load(Ordering::Relaxed) {
        (&THIN_NARROW, NARROW_KEY)
    } else {
        (&THIN, KEY)
    }
}

pub fn thin() -> bool {
    slot().0.load(Ordering::Relaxed)
}

/// La largeur de la colonne, repliée ou non.
fn width_of(thin: bool) -> f32 {
    if thin { COLUMN_THIN } else { COLUMN_WIDTH }
}

thread_local! {
    /// Ce qu'on en voit : ouvrir et replier est un ressort. La page, elle, a sa place tout de suite.
    static SEEN: Cell<Option<(Sprung, Clock)>> = const { Cell::new(None) };
}

/// La colonne telle qu'on la voit à cette image, et bouge-t-elle ? Une fois par image, par la coquille.
pub(crate) fn advance(window: &mut Window, cx: &App) -> bool {
    let target = width_of(thin());
    let Some((mut seen, mut clock)) = SEEN.get().filter(|_| !cx.reduce_motion()) else {
        SEEN.set(Some((Sprung::at(target), Clock::new())));
        return false;
    };
    if seen.target != target {
        seen.target = target;
        clock = Clock::new();
    }
    let moves = seen.value != target;
    if moves {
        seen.step(SLIDE, clock.tick(Instant::now()));
        if seen.rests(0.3) {
            seen.land();
        }
        window.request_animation_frame();
    }
    SEEN.set(Some((seen, clock)));
    moves
}

/// Sa largeur à cette image.
pub(crate) fn seen_width() -> f32 {
    SEEN.get().map_or_else(|| width_of(thin()), |(seen, _)| seen.value)
}

static DENSE: AtomicBool = AtomicBool::new(false);

/// Repliée dans une fenêtre basse, tout est empilé : les lignes se resserrent. Dit par la colonne à son rendu.
pub(super) fn set_dense(dense: bool) {
    DENSE.store(dense, Ordering::Relaxed);
}

pub(super) fn dense() -> bool {
    DENSE.load(Ordering::Relaxed)
}

/// Replie ou déplie, pour cette largeur-là : le choix fait en petite fenêtre ne vaut pas en grande.
pub fn toggle_thin(cx: &mut App) {
    let (choice, key) = slot();
    let thin = !choice.fetch_xor(true, Ordering::Relaxed);
    device::set(key, if thin { "true" } else { "false" }, cx);
    cx.refresh_windows();
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    fn after(raw: Option<&str>, every: bool) -> Value {
        serde_json::from_str(&super::with_lists(raw, every)).expect("un document")
    }

    #[test]
    fn the_two_lists_have_their_place_unless_one_took_them_out() {
        // Jamais rien touché, ou un document abîmé.
        for raw in [None, Some("{abîmé"), Some("[]")] {
            assert_eq!(after(raw, false), json!({ "watchlist": true, "favorites": true }));
        }
        // L'ancien web : ses deux `false` accompagnent un geste sur une AUTRE page.
        let web = r#"{"libraries":[],"favorites":false,"watchlist":false,"pluginsUnpinned":["a:/b"]}"#;
        let read = after(Some(web), false);
        assert_eq!(
            (&read["watchlist"], &read["pluginsUnpinned"]),
            (&json!(true), &json!(["a:/b"]))
        );
        // Le moteur n'écrit que la liste qu'on a touchée : retirée, elle le reste.
        let chosen = r#"{"favorites":false}"#;
        assert_eq!(
            after(Some(chosen), false),
            json!({ "watchlist": true, "favorites": false })
        );
        // « Réinitialiser » les rend toutes les deux.
        assert_eq!(
            after(Some(chosen), true),
            json!({ "watchlist": true, "favorites": true })
        );
        assert_eq!(after(Some(web), true)["pluginsUnpinned"], json!([]));
    }
}
