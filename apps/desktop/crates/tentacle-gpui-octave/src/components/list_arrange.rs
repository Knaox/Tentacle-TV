//! Une liste ordonnée par le compte (une playlist, « Titres likés ») — le pendant de `useListOrder` côté écran :
//! le champ de recherche de la liste, l'ordre que la règle du moteur rend, la barre, « Aucun titre ne
//! correspond » (`NoMatch`) et ce qui permet le glisser (l'ordre personnalisé, ni recherche ni filtre).

use std::rc::Rc;

use gpui::{AnyElement, App, AppContext, Context, Entity, IntoElement, SharedString, Subscription, Window};
use gpui_base::input::{InputEvent, InputState};
use serde_json::Value;
use tentacle_gpui_kit::components::{Button, empty_part};
use tentacle_gpui_kit::t;

use super::list_toolbar::{Toolbar, toolbar};
use crate::data::list_view::{self, Rows};

/// Le champ « Chercher dans la liste » d'une vue, et sa frappe qui part vers la liste.
pub struct ListSearch {
    pub input: Entity<InputState>,
    _changes: Subscription,
}

impl ListSearch {
    pub fn new<V: 'static>(key: &str, window: &mut Window, cx: &mut Context<V>) -> Self {
        let query = list_view::screen(key, cx).0;
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder(t!("music:listOrder.searchPlaceholder"))
                .default_value(query)
        });
        let list = key.to_owned();
        let changes = cx.subscribe_in(&input, window, move |_, state, event: &InputEvent, _, cx| {
            if let InputEvent::Change = event {
                list_view::set_query(&list, state.read(cx).value().to_string(), cx);
            }
        });
        Self {
            input,
            _changes: changes,
        }
    }
}

pub enum Arranged {
    /// Le serveur ne sait pas l'ordre des listes : la liste telle quelle, sans barre.
    Natural,
    /// Le tri du compte avant la première rangée : jamais une liste qui se réordonne sous les yeux.
    Waiting,
    Ready {
        /// La réponse de la règle (la même tant que rien n'a changé) et les rangs naturels qu'elle montre, dans l'ordre.
        told: Rc<Value>,
        order: Vec<usize>,
        bar: AnyElement,
        /// L'ordre personnalisé, sans recherche ni filtre : on peut glisser.
        can_drag: bool,
    },
}

/// Ce que montre la liste `key` de ces rangées (`list_view::row`).
/// `tools` : ce que la page ajoute à la barre, avant le tri.
pub fn arrange(
    key: &str,
    rows: &Rows,
    shared: bool,
    search: &ListSearch,
    tools: Option<AnyElement>,
    cx: &mut App,
) -> Arranged {
    if !list_view::capable(cx) {
        return Arranged::Natural;
    }
    let Some(prefs) = list_view::prefs(key, cx) else {
        return Arranged::Waiting;
    };
    let Some(told) = list_view::view(key, rows, shared, cx) else {
        return Arranged::Waiting;
    };
    let order = list_view::order(&told, rows.len());
    // Le glisser part de l'ordre AFFICHÉ, quel que soit le tri (vague 4L, L-8 : « quand je change l'ordre, il passe
    // en mode personnalisé ») : ni recherche ni filtre, la liste entière à l'écran (`reorderBlock`).
    let can_drag = told["block"].is_null() && order.len() == rows.len();
    let bar = toolbar(
        Toolbar {
            key,
            input: &search.input,
            told: &told,
            prefs: &prefs,
            shown: order.len(),
            total: rows.len(),
            tools,
        },
        cx,
    );
    Arranged::Ready {
        told,
        order,
        bar,
        can_drag,
    }
}

/// « Aucun titre ne correspond. » et « Tout afficher » (la recherche et le filtre retirés).
pub fn no_match(key: &str, search: &ListSearch) -> AnyElement {
    let (list, input) = (key.to_owned(), search.input.clone());
    let reset = Button::new(
        SharedString::from(format!("octave-list-reset-{key}")),
        t!("music:listOrder.reset"),
    )
    .on_click(move |_, window, cx| {
        input.update(cx, |state, cx| state.set_value("", window, cx));
        list_view::reset(&list, cx);
    });
    empty_part(
        t!("music:listOrder.noMatch"),
        Some(t!("music:listOrder.noMatchHint").into()),
        [reset.into_any_element()],
    )
    .into_any_element()
}
