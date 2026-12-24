//! Une liste ordonnée par le compte (une playlist, « Titres likés ») — le pendant de `useListOrder` côté écran :
//! le champ de recherche de la liste, l'ordre que la règle du moteur rend, la barre, « Aucun titre ne
//! correspond » (`NoMatch`) et ce qui permet le glisser (l'ordre personnalisé, ni recherche ni filtre).

use std::rc::Rc;

use gpui::{AnyElement, App, AppContext, Context, Entity, SharedString, Subscription, Window, div, prelude::*, px};
use gpui_base::input::{InputEvent, InputState};
use serde_json::Value;
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};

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
pub fn arrange(
    key: &str,
    rows: &Rows,
    shared: bool,
    search: &ListSearch,
    window: &mut Window,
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
        },
        window,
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
    let p = theme::palette();
    let (list, input) = (key.to_owned(), search.input.clone());
    div()
        .flex()
        .flex_col()
        .items_center()
        .gap_2()
        .py_12()
        .child(icon(Icon::MagnifyingGlass, px(28.0), p.text_tertiary))
        .child(
            div()
                .text_base()
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .child(t!("music:listOrder.noMatch")),
        )
        .child(
            div()
                .text_sm()
                .text_color(p.text_tertiary)
                .child(t!("music:listOrder.noMatchHint")),
        )
        .child(
            div()
                .id(SharedString::from(format!("octave-list-reset-{key}")))
                .mt_2()
                .px_4()
                .py_2()
                .rounded_full()
                .cursor_pointer()
                .bg(p.fill_subtle)
                .text_sm()
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_primary)
                .child(t!("music:listOrder.reset"))
                .on_click(move |_, window, cx| {
                    input.update(cx, |state, cx| state.set_value("", window, cx));
                    list_view::reset(&list, cx);
                }),
        )
        .into_any_element()
}
