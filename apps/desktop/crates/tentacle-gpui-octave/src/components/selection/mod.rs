//! La SÉLECTION MULTIPLE d'une liste de titres — `actions/selection/useListSelection.ts` : un seul magasin pour tout
//! Octave, une liste à la fois. Les règles sont au moteur (`octave.selection` : le clic, Cmd/Ctrl-clic, Maj-clic depuis
//! l'ancre, « Sélectionner », tout choisir, les gestes de la barre) ; ici, l'état qu'il rend et les gestes groupés.
//! Changer de page vide la sélection (la liste qui se démonte l'emporte).

pub mod bar;

use std::rc::Rc;

use gpui::{App, Global, Modifiers};
use serde_json::{Value, json};
use tentacle_gpui_kit::engine;

use crate::data::door;
use crate::data::models::Track;

/// D'où retirer les titres choisis (« Retirer d'ici ») : une playlist modifiable (le geste la relit au serveur).
#[derive(Clone)]
pub struct Removable {
    pub playlist: String,
    pub name: String,
}

/// La liste qui tient la sélection : ses titres dans l'ordre affiché, et ce qu'on peut en retirer.
#[derive(Clone)]
pub struct ListRef {
    pub owner: String,
    pub tracks: Rc<[Track]>,
    pub removable: Option<Removable>,
}

/// Un geste de la barre, tel que le moteur l'offre.
#[derive(Clone)]
pub struct Action {
    pub id: String,
    /// La clé i18n (espace `music`).
    pub label: String,
    pub destructive: bool,
}

#[derive(Default)]
struct Store {
    /// L'état rendu par le moteur (`OctaveSelectionState`), tel quel.
    state: Value,
    selecting: bool,
    list: Option<ListRef>,
    actions: Vec<Action>,
    /// Le cœur groupé : les titres qu'il touche.
    like_keys: Vec<String>,
}

impl Global for Store {}

fn keys(state: &Value) -> Vec<String> {
    state["keys"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|key| key.as_str().map(str::to_owned))
        .collect()
}

fn order(list: &ListRef) -> Vec<String> {
    list.tracks.iter().map(|track| track.key.clone()).collect()
}

/// La liste `owner` est-elle en sélection (un titre choisi, ou ouverte par « Sélectionner ») ?
pub fn selecting(owner: &str, cx: &App) -> bool {
    cx.try_global::<Store>()
        .is_some_and(|store| store.selecting && store.state["owner"].as_str() == Some(owner))
}

/// Ce titre de la liste `owner` est-il choisi ?
pub fn selected(owner: &str, key: &str, cx: &App) -> bool {
    cx.try_global::<Store>().is_some_and(|store| {
        store.state["owner"].as_str() == Some(owner)
            && store.state["keys"]
                .as_array()
                .is_some_and(|keys| keys.iter().any(|known| known == key))
    })
}

/// Rien n'est choisi nulle part (changement de page, « × »).
pub fn clear(cx: &mut App) {
    if cx.try_global::<Store>().is_some_and(|store| store.list.is_some()) {
        cx.set_global(Store::default());
        crate::components::fade::poke(cx);
    }
}

fn ask(op: Value, list: ListRef, cx: &mut App) {
    let mut intent = op;
    intent["type"] = json!("selection");
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let Ok(told) = door::ask(&client, intent).await else {
            return;
        };
        let state = told["state"].clone();
        let selecting = told["selecting"].as_bool().unwrap_or(false);
        cx.update(|cx| {
            let store = cx.default_global::<Store>();
            store.state = state;
            store.selecting = selecting;
            store.list = Some(list.clone());
            refresh_actions(list, cx);
            crate::components::fade::poke(cx);
        });
    })
    .detach();
}

/// Un geste (« toggle », « range ») sur ce titre — la case d'une rangée, ou un clic décidé par le moteur.
pub fn apply(list: ListRef, key: &str, gesture: &str, cx: &mut App) {
    let state = cx
        .try_global::<Store>()
        .map_or(Value::Null, |store| store.state.clone());
    let op = apply_op(&state, &list.owner, order(&list), key, gesture);
    ask(op, list, cx);
}

/// La question « apply » au moteur. Sans sélection encore (le magasin neuf, ou vidé par `clear`), l'état est `null` :
/// il n'est alors PAS envoyé — le moteur prend l'état vide par défaut, mais refuse un `null` (`invalid_intent`), et la
/// case d'une rangée ne cochait rien au premier clic (retour de Damien du 06/12).
fn apply_op(state: &Value, owner: &str, order: Vec<String>, key: &str, gesture: &str) -> Value {
    let mut op = json!({ "op": "apply", "owner": owner, "order": order, "key": key, "gesture": gesture });
    if state.is_object() {
        op["state"] = state.clone();
    }
    op
}

/// Un clic sur une rangée : lire (`on_play`), ou choisir — le moteur décide (`clickGesture`).
pub fn click(list: ListRef, key: String, modifiers: Modifiers, on_play: Rc<dyn Fn(&mut App)>, cx: &mut App) {
    let selecting = selecting(&list.owner, cx);
    let modifiers = json!({ "metaKey": modifiers.platform, "ctrlKey": modifiers.control, "shiftKey": modifiers.shift });
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let told = door::ask(
            &client,
            json!({ "type": "selection", "op": "click", "modifiers": modifiers, "selecting": selecting }),
        )
        .await;
        let gesture = told.ok().and_then(|told| told["gesture"].as_str().map(str::to_owned));
        cx.update(|cx| match gesture.as_deref() {
            Some("toggle") | Some("range") => apply(list, &key, gesture.as_deref().unwrap_or("toggle"), cx),
            _ => on_play(cx),
        });
    })
    .detach();
}

/// « Sélectionner » : la sélection de cette liste s'ouvre, vide (`openSelection`).
pub fn start(list: ListRef, cx: &mut App) {
    let op = json!({ "op": "open", "owner": list.owner });
    ask(op, list, cx);
}

/// Échap : la sélection en cours se referme ; vrai s'il y en avait une.
pub fn close_any(cx: &mut App) -> bool {
    let open = cx.try_global::<Store>().is_some_and(|store| store.selecting);
    if open {
        clear(cx);
    }
    open
}

/// Cmd/Ctrl-A : toute la liste, seulement si une sélection est en cours (sinon la touche garde son sens).
pub fn select_all_if_selecting(cx: &mut App) {
    if cx.try_global::<Store>().is_some_and(|store| store.selecting) {
        select_all(cx);
    }
}

/// « Tout sélectionner » de la barre.
pub fn select_all(cx: &mut App) {
    let Some((list, open)) = cx
        .try_global::<Store>()
        .and_then(|store| Some((store.list.clone()?, store.state["open"] == true)))
    else {
        return;
    };
    let op = json!({ "op": "selectAll", "owner": list.owner, "order": order(&list), "open": open });
    ask(op, list, cx);
}

/// Les gestes offerts : le cœur groupé d'abord (`bulkLikePlan`), puis la barre (`selectionActions`).
fn refresh_actions(list: ListRef, cx: &mut App) {
    let chosen = chosen_tracks(&list, cx);
    let tracks: Vec<Value> = chosen
        .iter()
        .map(|track| {
            json!({ "key": track.key, "liked": crate::data::likes::liked(track, cx), "canLike": track.jellyfin_id.is_some() })
        })
        .collect();
    let context = json!({
        "count": chosen.len(),
        "canAddToPlaylist": chosen.iter().any(|track| track.jellyfin_id.is_some()),
        "canQueue": true,
        "like": null,
        "canRemove": list.removable.is_some(),
    });
    let client = engine::client(cx);
    cx.spawn(async move |cx| {
        let plan = door::ask(
            &client,
            json!({ "type": "selection", "op": "actions", "context": context, "tracks": tracks }),
        )
        .await;
        let Ok(plan) = plan else { return };
        let like_keys = keys(&plan["like"]);
        let mut context = context;
        if !like_keys.is_empty() {
            context["like"] = json!({ "liked": plan["like"]["liked"] });
        }
        let Ok(told) = door::ask(
            &client,
            json!({ "type": "selection", "op": "actions", "context": context }),
        )
        .await
        else {
            return;
        };
        let actions: Vec<Action> = told["actions"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|action| {
                Some(Action {
                    id: action["id"].as_str()?.to_owned(),
                    label: action["label"].as_str()?.to_owned(),
                    destructive: action["destructive"].as_bool().unwrap_or(false),
                })
            })
            .collect();
        cx.update(|cx| {
            let store = cx.default_global::<Store>();
            store.actions = actions;
            store.like_keys = like_keys;
            crate::components::fade::poke(cx);
        });
    })
    .detach();
}

/// Les titres choisis, dans l'ordre de la liste.
fn chosen_tracks(list: &ListRef, cx: &App) -> Vec<Track> {
    let chosen = cx
        .try_global::<Store>()
        .map(|store| keys(&store.state))
        .unwrap_or_default();
    list.tracks
        .iter()
        .filter(|track| chosen.contains(&track.key))
        .cloned()
        .collect()
}

#[cfg(test)]
mod tests {
    use serde_json::{Value, json};

    use super::apply_op;

    /// La question telle que la porte la lit (`door::ask`).
    fn reads(mut op: Value) -> bool {
        op["type"] = json!("selection");
        op["domain"] = json!("octave");
        serde_json::from_value::<tentacle_client::OctaveIntent>(op).is_ok()
    }

    #[test]
    fn la_case_coche_des_le_premier_clic_sans_selection_encore() {
        let order = vec!["a".to_owned(), "b".to_owned()];
        // Ce que la case envoyait : `state: null` au premier clic — refusé par la porte, rien ne se cochait.
        let before =
            json!({ "op": "apply", "state": null, "owner": "l", "order": order, "key": "a", "gesture": "toggle" });
        assert!(!reads(before));
        assert!(reads(apply_op(&Value::Null, "l", order.clone(), "a", "toggle")));
        let state = json!({ "owner": "l", "keys": ["a"], "anchor": "a", "open": false });
        let op = apply_op(&state, "l", order, "b", "range");
        assert_eq!(op["state"], state);
        assert!(reads(op));
    }
}
