//! Les morceaux communs des lignes fines des réglages : `SubSetting` (titre, phrase, contrôle à
//! droite), le curseur d'un délai (`SegmentDelaySlider`), et les noms `'static` des contrôles locaux.
use gpui::{AnyElement, ParentElement, Styled, div, prelude::*, px};
use tentacle_gpui_kit::components::Range;
use tentacle_gpui_kit::theme;

/// `SubSetting` : le titre (14 / 600), la phrase (13, tertiaire, 62 caractères), le contrôle à droite.
pub(super) fn sub_setting(title: String, hint: Option<String>, trailing: Option<AnyElement>) -> gpui::Div {
    let p = theme::palette();
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_between()
        .gap_x(px(20.0))
        .gap_y(px(8.0))
        .child(
            div()
                .flex_1()
                .min_w(px(224.0))
                .child(
                    div()
                        .text_size(px(14.0))
                        .font_weight(theme::WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(title),
                )
                .children(hint.map(|hint| {
                    div()
                        .mt(px(2.0))
                        .max_w(px(560.0))
                        .text_size(px(13.0))
                        .line_height(px(21.0))
                        .text_color(p.text_tertiary)
                        .child(hint)
                })),
        )
        .children(trailing.map(|control| div().flex_none().child(control)))
}

/// Le curseur d'un délai (`SegmentDelaySlider`, `NextCountdownSlider`) : titre et valeur sur une
/// ligne, la phrase, la piste (384 au plus).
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
        .when(disabled, |slider| slider.opacity(0.5))
        .child(
            div()
                .flex()
                .items_baseline()
                .justify_between()
                .gap(px(16.0))
                .text_size(px(14.0))
                .font_weight(theme::WEIGHT_SEMIBOLD)
                .child(div().text_color(p.text_primary).child(title))
                .child(div().text_color(p.text_secondary).child(value)),
        )
        .child(
            div()
                .mt(px(2.0))
                .max_w(px(560.0))
                .text_size(px(13.0))
                .line_height(px(21.0))
                .text_color(p.text_tertiary)
                .child(hint),
        )
        .child(
            div()
                .relative()
                .children(tentacle_gpui_kit::bench::probe(id))
                .mt(px(12.0))
                .w_full()
                .max_w(px(384.0))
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
