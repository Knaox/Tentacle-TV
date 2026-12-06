//! Le CHAMP DE CHOIX des réglages (`select` à l'habit `.field` du web : 40 de haut, rayon 10,
//! `--fill-subtle`, liseré de 1) et sa liste dans un menu ancré du kit.
use gpui::{App, ClickEvent, Div, ElementId, ParentElement, Pixels, SharedString, Styled, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{MenuItem, dropdown, menu};
use tentacle_gpui_kit::{Icon, bench, icon, theme};

type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

pub struct SelectProps {
    pub id: SharedString,
    pub width: Pixels,
    pub open: bool,
    /// (valeur, libellé), dans l'ordre de la liste.
    pub options: Vec<(String, String)>,
    pub value: String,
}

pub fn select(
    props: SelectProps,
    on_toggle: Click,
    on_pick: impl Fn(String) -> Click,
    on_dismiss: impl Fn(&gpui::MouseDownEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let p = theme::palette();
    let label = props
        .options
        .iter()
        .find(|(value, _)| *value == props.value)
        .map(|(_, label)| label.clone())
        .unwrap_or_default();
    let trigger = div()
        .id(ElementId::Name(props.id.clone()))
        // Le repère du banc (inerte hors banc) : `find` le trouve par l'identifiant du champ.
        .relative()
        .children(bench::probe(props.id.to_string()))
        .w(props.width)
        .h(px(40.0))
        .px(px(14.0))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .rounded(theme::RADIUS_MD)
        .bg(p.fill_subtle)
        .border_1()
        .border_color(p.border_subtle)
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(p.text_primary)
        .cursor_pointer()
        .child(div().min_w_0().truncate().child(label))
        .child(icon(Icon::CaretDown, px(14.0), p.text_secondary))
        .on_click(on_toggle);
    let mut list = menu();
    for (index, (value, label)) in props.options.into_iter().enumerate() {
        let checked = value == props.value;
        list = list.child(
            MenuItem::new(ElementId::NamedInteger(props.id.clone(), index as u64), label)
                .checked(checked)
                .on_click(on_pick(value)),
        );
    }
    dropdown(
        SharedString::from(format!("{}-menu", props.id)),
        props.open,
        trigger,
        list,
        on_dismiss,
    )
}
