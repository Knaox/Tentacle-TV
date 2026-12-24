//! UN LONG CHOIX (cinquante plateformes) : les premiers seulement — la vue les range, les plus connus devant —, ce qui
//! est déjà pris, une recherche au-dessus, et « Tout voir ». Rien d'écrit pour une extension : le nombre de choix décide.
use gpui::{Context, Div, Window, div, prelude::*, px};
use tentacle_client::{ViewField, ViewOption};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, InputEvent, InputState, SearchField};
use tentacle_gpui_kit::t;
use tentacle_gpui_kit::theme;

use super::FieldSet;
use crate::look;

/// Au-delà, une recherche et une liste courte.
const LONG: usize = 18;
/// Ce qu'on montre alors d'emblée.
const FIRST: usize = 12;

/// La clé de sa recherche, à part des saisies du champ.
fn find_key(field: &ViewField) -> String {
    format!("{}?find", field.key)
}

/// Le texte replié pour une recherche : ni casse, ni accents courants. PUR.
fn folded(text: &str) -> String {
    let plain = |c: char| match c {
        'à' | 'â' | 'ä' | 'á' | 'ã' => 'a',
        'é' | 'è' | 'ê' | 'ë' => 'e',
        'î' | 'ï' | 'í' => 'i',
        'ô' | 'ö' | 'ó' | 'õ' => 'o',
        'û' | 'ü' | 'ù' | 'ú' => 'u',
        'ç' => 'c',
        _ => c,
    };
    text.trim().to_lowercase().chars().map(plain).collect()
}

/// Les rangs à montrer, et combien restent cachés. PUR.
pub(super) fn shown(options: &[ViewOption], chosen: &[String], find: &str, whole: bool) -> (Vec<usize>, usize) {
    let every = 0..options.len();
    let find = folded(find);
    if !find.is_empty() {
        return (
            every.filter(|at| folded(&options[*at].label).contains(&find)).collect(),
            0,
        );
    }
    if whole || options.len() <= LONG {
        return (every.collect(), 0);
    }
    let kept: Vec<usize> = every
        .filter(|at| *at < FIRST || chosen.contains(&options[*at].value))
        .collect();
    let hidden = options.len() - kept.len();
    (kept, hidden)
}

/// Ce qui encadre un long choix : sa recherche, les rangs à montrer, et sous eux « Tout voir » ou « Aucun résultat ».
pub(super) struct Long {
    pub search: Option<SearchField>,
    pub shown: Vec<usize>,
    pub after: Option<Div>,
}

impl FieldSet {
    pub(super) fn long_choice(
        &mut self,
        field: &ViewField,
        chosen: &[String],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Long {
        if field.options.len() <= LONG {
            return Long {
                search: None,
                shown: (0..field.options.len()).collect(),
                after: None,
            };
        }
        let key = find_key(field);
        let state = match self.inputs.get(&key) {
            Some((state, _)) => state.clone(),
            None => {
                let state = cx.new(|cx| InputState::new(window, cx).placeholder(t!("common:search")));
                let typed = cx.subscribe(&state, |_, _, event: &InputEvent, cx| {
                    if matches!(event, InputEvent::Change) {
                        cx.notify();
                    }
                });
                self.inputs.insert(key.clone(), (state.clone(), typed));
                state
            }
        };
        let find = state.read(cx).value().to_string();
        let (shown, hidden) = shown(&field.options, chosen, &find, self.whole.contains(&key));
        let after = if hidden > 0 {
            let more = format!("{} ({})", t!("common:seeAll"), field.options.len());
            let button = Button::new(look::id(&self.scope, &format!("{}-whole", field.key)), more)
                .variant(ButtonVariant::Ghost)
                .size(ButtonSize::Small)
                .on_click(cx.listener(move |set, _, _, cx| {
                    set.whole.insert(key.clone());
                    cx.notify();
                }));
            Some(div().flex().child(button))
        } else if shown.is_empty() {
            Some(
                div()
                    .text_size(px(14.0))
                    .text_color(theme::palette().text_tertiary)
                    .child(t!("common:noResults")),
            )
        } else {
            None
        };
        Long {
            search: Some(SearchField::new(&state).small()),
            shown,
            after,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn options(count: usize) -> Vec<ViewOption> {
        let one = |at: usize| ViewOption {
            value: at.to_string(),
            label: format!("Chaîne {at}"),
            hint: None,
            image: None,
            disabled: false,
        };
        (0..count).map(one).collect()
    }

    #[test]
    fn a_long_choice_shows_its_first_ones_and_what_is_taken() {
        let (seen, hidden) = shown(&options(56), &["40".to_owned()], "", false);
        assert_eq!((seen.len(), seen.last(), hidden), (13, Some(&40), 43));
        assert_eq!(shown(&options(56), &[], "", true), ((0..56).collect(), 0));
        assert_eq!(
            shown(&options(18), &[], "", false).0.len(),
            18,
            "une courte se montre entière"
        );
    }

    #[test]
    fn a_search_looks_everywhere_without_accents() {
        assert_eq!(shown(&options(56), &[], " CHAINE 55", false), (vec![55], 0));
        assert!(shown(&options(56), &[], "rien", false).0.is_empty());
    }
}
