//! « Trois vérifications, de la plus courante à la plus rare » : le survol sur cet appareil, les titres, le
//! serveur — chacune avec son état VRAI, relu à l'ouverture, et le geste qui y mène.
use gpui::{AnyElement, App, IntoElement, ParentElement, Styled, Window, div, px};
use tentacle_gpui_kit::components::{Button, ButtonSize, TitleSize, Tone, tag, title};
use tentacle_gpui_kit::{bench, t, theme};

use super::guide_status::Verdict;
use super::prose;

/// Une vérification.
pub(super) struct Check {
    pub id: &'static str,
    pub title: String,
    pub body: String,
    /// Le ton de son étiquette, et ce qu'elle dit.
    pub state: (Tone, String),
    pub button: Option<Button>,
}

/// L'étiquette d'un verdict : `good`, ou `bad`, ou « Pas vérifié ».
pub(super) fn state_of(verdict: &Verdict, good: String, bad: String) -> (Tone, String) {
    match verdict {
        Verdict::Unknown => (Tone::Neutral, t!("mueSettings:trailers.unknown")),
        Verdict::Good => (Tone::Success, good),
        Verdict::Bad(_) => (Tone::Warning, bad),
    }
}

/// Le corps d'une vérification : ce qui ne va pas, sinon ce qu'elle regarde.
pub(super) fn body_of(verdict: &Verdict, usual: String) -> String {
    match verdict {
        Verdict::Bad(said) => said.clone(),
        _ => usual,
    }
}

pub(super) fn go(id: &'static str, label: String, on_click: impl Fn(&mut Window, &mut App) + 'static) -> Button {
    Button::new(id, label)
        .size(ButtonSize::Small)
        .on_click(move |_, window, cx| on_click(window, cx))
}

fn card(rank: usize, check: Check, width: gpui::Pixels) -> AnyElement {
    let p = theme::palette();
    let (tone, said) = check.state;
    tentacle_gpui_kit::components::panel()
        .relative()
        .children(bench::probe(format!("guide.check.{}", check.id)))
        .min_w_0()
        .px(px(22.0))
        .py(px(20.0))
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .font_family(theme::FONT_TITLE)
                        .font_weight(theme::WEIGHT_EXTRABOLD)
                        .text_size(px(44.0))
                        .line_height(px(44.0))
                        .text_color(p.accent)
                        .child(rank.to_string()),
                )
                .child(tag(said, tone)),
        )
        .child(title(check.title, TitleSize::D3).max_width(width - px(44.0)).lines(3))
        .child(prose(check.body).flex_1())
        .children(check.button.map(|button| div().flex().child(button)))
        .into_any_element()
}

/// Les trois, côte à côte ; l'une sous l'autre quand la page est étroite.
pub(super) fn checks(list: [Check; 3], width: gpui::Pixels) -> gpui::Div {
    let columns = if width < px(720.0) { 1 } else { 3 };
    let gap = px(14.0);
    let each = (width - gap * f32::from(columns - 1)) / f32::from(columns);
    div().mt(px(36.0)).grid().grid_cols(columns).gap(gap).children(
        list.into_iter()
            .enumerate()
            .map(|(index, check)| card(index + 1, check, each)),
    )
}
