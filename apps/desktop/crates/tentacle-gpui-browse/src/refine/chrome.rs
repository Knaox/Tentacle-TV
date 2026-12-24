//! L'HABILLAGE d'« Affiner » : les compteurs, les cinq gestes sous la pile, la légende du clavier.
use gpui::{AnyElement, App, ClickEvent, Context, Div, Window, div, prelude::*, px};
use tentacle_client::SwipeVerdict;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, IconButton};
use tentacle_gpui_kit::{Icon, i18n, page, theme};

use super::RefinePage;

/// L'affiche du dessus : 330 au plus, 40 % de la hauteur dans une petite fenêtre.
pub(super) fn card_width(window: &Window) -> f32 {
    let height = f32::from(page::height(window));
    (height * 0.4).clamp(200.0, 330.0).round()
}

/// « 34 j'aime · 6 coups de cœur · 11 pas pour moi ».
pub(super) fn counts(page: &RefinePage) -> Div {
    let counts = page.deck.counts;
    let said = [
        ("swipe:countLike", counts.like),
        ("swipe:countSuper", counts.superlike),
        ("mueDiscover:dislikes", counts.dislike),
    ]
    .map(|(key, count)| i18n::tr_with(key, &[("count", (count as i64).to_string())]));
    div()
        .text_size(px(15.0))
        .line_height(px(22.0))
        .text_color(theme::palette().text_secondary)
        .child(said.join(" · "))
}

/// Le geste d'un bouton : ce verdict, ou (`None`) l'annulation du dernier.
fn judge(
    verdict: Option<SwipeVerdict>,
    cx: &Context<RefinePage>,
) -> impl Fn(&ClickEvent, &mut Window, &mut App) + use<> {
    let page = cx.entity().downgrade();
    move |_, window, cx| {
        let _ = page.update(cx, |page, cx| page.decide(verdict, window, cx));
    }
}

/// Les cinq gestes : annuler, pas pour moi, coup de cœur, j'aime, passer.
pub(super) fn controls(top: bool, undo: bool, cx: &Context<RefinePage>) -> Div {
    let small = |id: &'static str, glyph: Icon, label: &str, on: bool| {
        IconButton::new(id, glyph)
            .variant(ButtonVariant::Soft)
            .disabled(!on)
            .title(i18n::tr(label))
    };
    let large = |id: &'static str, glyph: Icon, label: &str, variant: ButtonVariant| {
        Button::new(id, i18n::tr(label))
            .variant(variant)
            .size(ButtonSize::Large)
            .icon(glyph)
            .disabled(!top)
    };
    let gestures: [AnyElement; 5] = [
        small("refine.undo", Icon::ArrowCounterClockwise, "swipe:undo", undo)
            .on_click(judge(None, cx))
            .into_any_element(),
        large("refine.dislike", Icon::X, "swipe:dislike", ButtonVariant::Soft)
            .on_click(judge(Some(SwipeVerdict::Dislike), cx))
            .into_any_element(),
        large(
            "refine.superlike",
            Icon::HeartFill,
            "swipe:superlike",
            ButtonVariant::Play,
        )
        .on_click(judge(Some(SwipeVerdict::Superlike), cx))
        .into_any_element(),
        large("refine.like", Icon::CheckBold, "swipe:like", ButtonVariant::Soft)
            .on_click(judge(Some(SwipeVerdict::Like), cx))
            .into_any_element(),
        small("refine.skip", Icon::ArrowDown, "swipe:skip", top)
            .on_click(judge(Some(SwipeVerdict::Skip), cx))
            .into_any_element(),
    ];
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .justify_center()
        .gap(px(14.0))
        .children(gestures)
}

/// Les touches et ce qu'elles font.
fn keys() -> [(String, String); 6] {
    let key = |key: &str, label: &str| (key.to_owned(), i18n::tr(label));
    [
        key("←", "swipe:keyLeft"),
        key("→", "swipe:keyRight"),
        key("↑", "swipe:keyUp"),
        key("↓", "swipe:keyDown"),
        key("Z", "swipe:keyUndo"),
        (i18n::tr("swipe:keySpace"), i18n::tr("swipe:keyInfo")),
    ]
}

/// La légende du clavier : en colonne à droite de la pile, en ligne sous les gestes dans une petite fenêtre.
pub(super) fn legend(column: bool) -> Div {
    let p = theme::palette();
    let lines = keys().map(|(key, label)| div().whitespace_nowrap().child(format!("{key}  {label}")));
    div()
        .flex()
        .text_color(p.text_tertiary)
        .when(column, |legend| {
            legend
                .flex_col()
                .gap(px(11.0))
                .text_size(px(15.0))
                .line_height(px(22.0))
        })
        .when(!column, |legend| {
            legend
                .flex_wrap()
                .justify_center()
                .gap_x(px(18.0))
                .gap_y(px(4.0))
                .text_size(px(13.0))
                .line_height(px(20.0))
        })
        .children(lines)
}
