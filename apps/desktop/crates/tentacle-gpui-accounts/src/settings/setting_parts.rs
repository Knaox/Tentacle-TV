//! Les morceaux communs des réglages fins : la ligne d'un détail (`sub_setting`), le curseur d'un délai,
//! et les noms `'static` des contrôles locaux.
use gpui::{AnyElement, ParentElement, Styled, div, prelude::*, px};
use tentacle_gpui_kit::components::Range;
use tentacle_gpui_kit::theme;

use super::line::{line, line_hint, line_title};

/// Un détail : le titre, la phrase, le contrôle à droite.
pub(super) fn sub_setting(title: String, hint: Option<String>, trailing: Option<AnyElement>) -> gpui::Div {
    line(title, hint.map(Into::into), trailing)
}

/// Le curseur d'un délai : titre et valeur sur une ligne, la phrase, la piste (420 au plus).
pub(super) fn delay_slider(
    id: &'static str,
    title: String,
    value: String,
    hint: String,
    range: Range,
    disabled: bool,
) -> gpui::Div {
    let p = theme::palette();
    div()
        .py(px(14.0))
        .when(disabled, |slider| slider.opacity(0.5))
        .child(
            div()
                .flex()
                .items_baseline()
                .justify_between()
                .gap(px(16.0))
                .child(line_title(title))
                .child(
                    div()
                        .flex_none()
                        .text_size(px(15.0))
                        .font_weight(theme::WEIGHT_650)
                        .text_color(p.accent)
                        .child(value),
                ),
        )
        .child(line_hint(hint))
        .child(
            div()
                .relative()
                .children(tentacle_gpui_kit::bench::probe(id))
                .mt(px(10.0))
                .w_full()
                .max_w(px(420.0))
                .child(range),
        )
}

/// Un nom `'static` pour un groupe ou un repère (les contrôles locaux les veulent ainsi) : une
/// poignée de noms par page, gardés pour la vie de l'app.
pub(super) fn leak_group(key: &str) -> &'static str {
    leak(format!("segment-{key}"))
}

pub(super) fn leak_probe(what: &str, key: &str) -> &'static str {
    leak(format!("settings.{what}.{key}"))
}

fn leak(name: String) -> &'static str {
    use std::collections::BTreeSet;
    use std::sync::Mutex;
    static NAMES: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());
    let mut names = NAMES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Some(found) = names.get(name.as_str()) {
        return found;
    }
    let leaked: &'static str = Box::leak(name.into_boxed_str());
    names.insert(leaked);
    leaked
}
