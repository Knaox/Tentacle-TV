//! Le CHOIX SEGMENTÉ des réglages : celui du kit (`.seg` de la maquette), ses clés `'static`.
use gpui::{App, ParentElement, SharedString, Styled, Window, div};
use tentacle_gpui_kit::bench;
use tentacle_gpui_kit::components::Segmented;

pub struct Segment {
    pub id: &'static str,
    pub label: SharedString,
}

/// `(clé, libellé)` en segments.
pub fn segments<const N: usize>(choices: [(&'static str, String); N]) -> Vec<Segment> {
    choices
        .into_iter()
        .map(|(id, label)| Segment {
            id,
            label: label.into(),
        })
        .collect()
}

pub fn segmented(
    group: &'static str,
    value: &str,
    segments: Vec<Segment>,
    on_pick: impl Fn(&'static str, &mut Window, &mut App) + 'static,
) -> gpui::Div {
    let keys: Vec<&'static str> = segments.iter().map(|segment| segment.id).collect();
    let mut choice = Segmented::new(group).selected(value.to_owned());
    for segment in segments {
        choice = choice.option(segment.id, segment.label);
    }
    let choice = choice.on_select(move |key, window, cx| {
        if let Some(key) = keys.iter().find(|known| **known == key) {
            on_pick(key, window, cx);
        }
    });
    // La pilule garde sa largeur : jamais étirée par son parent.
    div().flex().child(
        div()
            .relative()
            .children(bench::probe(format!("settings.segment.{group}")))
            .child(choice),
    )
}
