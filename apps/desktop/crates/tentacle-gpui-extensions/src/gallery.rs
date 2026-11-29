//! La GALERIE des vues (`/dev/vues`, `/dev/vues/:exemple`) : des vues d'EXEMPLE dessinées sans
//! serveur ni extension — c'est là qu'on juge un nœud, en sombre et en clair, avant de le voir dans
//! une vraie page. Les gestes n'y font rien (aucun moteur derrière).
//!
//! Rien n'est embarqué : les exemples se lisent dans un FICHIER donné au lancement
//! (`TENTACLE_VIEWS_GALLERY=<chemin>`) — les cas de parité du moteur
//! (`core/parity/extensions/viewDocument.cases.json` : `{ cases: [{ expected: <vue lue> }] }`) ou
//! une simple liste de vues lues. Sans cette variable, la galerie n'existe pas.
use std::rc::Rc;

use gpui::{App, AppContext, Context, Entity, IntoElement, Render, Window, div, prelude::*, px};
use serde_json::Value;
use tentacle_client::ViewDocument;
use tentacle_gpui_kit::components::Segmented;
use tentacle_gpui_kit::route;
use tentacle_gpui_kit::theme;

use crate::ask::ViewAddress;
use crate::stack::ViewStack;

/// La variable qui donne le fichier des exemples.
const GALLERY_ENV: &str = "TENTACLE_VIEWS_GALLERY";

/// Les vues d'un fichier d'exemples, dans l'ordre (ce qui n'est pas une vue lue et les doublons
/// de titre tombent).
fn examples(text: &str) -> Vec<ViewDocument> {
    let Ok(root) = serde_json::from_str::<Value>(text) else {
        return Vec::new();
    };
    let list = root
        .get("cases")
        .unwrap_or(&root)
        .as_array()
        .cloned()
        .unwrap_or_default();
    let mut seen = Vec::new();
    list.into_iter()
        .filter_map(|case| {
            let view = case.get("expected").cloned().unwrap_or(case);
            serde_json::from_value::<ViewDocument>(view).ok()
        })
        .filter(|view: &ViewDocument| {
            let fresh = !seen.contains(&view.title);
            seen.push(view.title.clone());
            fresh
        })
        .collect()
}

fn load() -> Vec<ViewDocument> {
    std::env::var(GALLERY_ENV)
        .ok()
        .and_then(|path| std::fs::read_to_string(path).ok())
        .map(|text| examples(&text))
        .unwrap_or_default()
}

struct Gallery {
    examples: Vec<ViewDocument>,
    shown: usize,
    stack: Option<Entity<ViewStack>>,
}

impl Gallery {
    fn new(shown: usize, cx: &mut Context<Self>) -> Self {
        let mut gallery = Self {
            examples: load(),
            shown: 0,
            stack: None,
        };
        gallery.show(shown, cx);
        gallery
    }

    fn show(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(view) = self.examples.get(index).cloned() else {
            return;
        };
        self.shown = index;
        let address = ViewAddress {
            plugin_id: "exemple".to_owned(),
            path: format!("/views/{index}"),
            state: view.state.clone(),
        };
        self.stack = Some(cx.new(|cx| ViewStack::fixed(address, Rc::new(view), cx)));
        cx.notify();
    }
}

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut picker = Segmented::new("ext-gallery-pick");
        for (index, view) in self.examples.iter().enumerate() {
            picker = picker.option(index.to_string(), view.title.clone());
        }
        let me = cx.weak_entity();
        let picker = picker.selected(self.shown.to_string()).on_select(move |key, _, cx| {
            let index = key.parse().unwrap_or(0);
            let _ = me.update(cx, |gallery, cx| gallery.show(index, cx));
        });
        div().id("ext-gallery").size_full().overflow_y_scroll().child(
            div()
                .w_full()
                .pt(theme::TOPNAV_HEIGHT + px(28.0))
                .px(theme::ROW_GUTTER_DESKTOP)
                .pb(px(72.0))
                .flex()
                .flex_col()
                .gap(px(24.0))
                .child(div().flex().child(picker))
                .children(self.stack.clone()),
        )
    }
}

pub(crate) fn init(cx: &mut App) {
    if std::env::var_os(GALLERY_ENV).is_none() {
        return;
    }
    route::register(cx, "/dev/vues", |_, _, _, cx| cx.new(|cx| Gallery::new(0, cx)).into());
    route::register(cx, "/dev/vues/:example", |_, params, _, cx| {
        let shown = params.get("example").and_then(|index| index.parse().ok()).unwrap_or(0);
        cx.new(|cx| Gallery::new(shown, cx)).into()
    });
}

#[cfg(test)]
mod tests {
    use super::examples;

    #[test]
    fn the_examples_of_the_contract_are_read_from_the_parity_cases() {
        let path = concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../core/parity/extensions/viewDocument.cases.json"
        );
        let text = std::fs::read_to_string(path).unwrap_or_default();
        let views = examples(&text);
        // Les trois exemples du contrat (une liste à onglets, une administration, un hub) et les
        // petits cas de lecture : chacun une vue lue, sans doublon de titre.
        assert!(views.len() >= 3, "{} vues lues", views.len());
        assert!(views.iter().all(|view| view.contract == 1 && !view.body.is_empty()));
    }

    #[test]
    fn a_plain_list_of_views_is_read_too() {
        let text = r#"[{"contract":1,"title":"A","subtitle":null,"state":{},"refreshMs":null,"toolbar":[],
            "body":[{"kind":"divider"}]}, {"pas":"une vue"}]"#;
        assert_eq!(examples(text).len(), 1);
    }
}
