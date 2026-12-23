//! Ce que l'appareil garde de la colonne : est-elle REPLIÉE ; et sa liste d'office.
//!
//! **Ma liste et Mes favoris** ont leur place dans la colonne pour qui n'a rien choisi. La barre du haut les
//! tenait hors d'elle d'office, et l'ancien web écrivait ses deux `false` au moindre geste sur une AUTRE
//! page (`usePinnedNav.ts` : tout le document) : un `false` n'y dit donc rien d'un choix. Celui que le
//! moteur écrit ne vient que d'un geste sur cette liste-là. D'où une reprise, une seule fois par appareil ;
//! après elle, le document ne dit plus que des choix, et le moteur seul le lit.
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::App;
use serde_json::{Value, json};
use tentacle_gpui_kit::device;

/// `true` : repliée. Jamais renommée.
const KEY: &str = "tentacle_column_thin";

/// `"1"` : la reprise des deux listes est faite. Jamais renommée.
const LISTS_KEY: &str = "tentacle_column_lists";
/// Le document du moteur (`library/nav_bar/rules.rs` : `PINNED_NAV_KEY`), et les deux listes.
const PINNED_KEY: &str = "tentacle_pinned_nav";
const LISTS: [&str; 2] = ["watchlist", "favorites"];

static THIN: AtomicBool = AtomicBool::new(false);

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
    document.to_string()
}

/// « Réinitialiser » : les deux listes reviennent.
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
}

pub fn thin() -> bool {
    THIN.load(Ordering::Relaxed)
}

pub fn toggle_thin(cx: &mut App) {
    let thin = !thin();
    THIN.store(thin, Ordering::Relaxed);
    device::set(KEY, if thin { "true" } else { "false" }, cx);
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
    }
}
