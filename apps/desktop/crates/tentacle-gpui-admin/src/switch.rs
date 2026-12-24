//! L'interrupteur des pages d'administration : celui du KIT (`components::Switch`, `.ctl-switch`),
//! derrière la signature d'avant pour ne pas toucher ses appelants. Le kit joue lui-même le
//! glissement à chaque bascule (et jamais à l'arrivée) : `animate` ne sert plus.
use gpui::{App, ClickEvent, ElementId, IntoElement, ParentElement, Styled, Window, div};
use tentacle_gpui_kit::bench;
use tentacle_gpui_kit::components::Switch;

pub fn switch(
    id: impl Into<ElementId>,
    on: bool,
    disabled: bool,
    _animate: bool,
    on_toggle: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let id: ElementId = id.into();
    div().relative().children(bench::probe(id.to_string())).child(
        Switch::new(id, on)
            .disabled(disabled)
            // Le kit rend le nouvel état ; les pages, elles, basculent d'après le leur.
            .on_change(move |_, window, cx| on_toggle(&ClickEvent::default(), window, cx)),
    )
}
