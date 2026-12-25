//! CE QUI MANQUE ENCORE d'une feuille ouverte : des places à la forme de ce qui vient — ses gestes sous le titre, son
//! résumé, une rangée —, posées dans une feuille qui a déjà sa hauteur. Rien ne bouge quand la vue arrive.
use gpui::{Context, Div, Pixels, div, prelude::*, px};
use tentacle_client::{ViewTextStyle, ViewTone};
use tentacle_gpui_kit::components::skeleton;
use tentacle_gpui_kit::theme::{TextScaleExt, TitleSize};
use tentacle_gpui_kit::{bench, theme};

use crate::pane::Pane;

/// Les gestes d'une fiche : un grand, deux moyens, des ronds.
const GESTURES: [f32; 5] = [148.0, 172.0, 40.0, 40.0, 40.0];
const GESTURE: f32 = 40.0;
/// Entre le titre d'une section et ce qu'elle porte.
pub(crate) const SECTION_GAP: Pixels = px(18.0);
/// La clé du résumé pendant l'attente (déplié ou non).
pub(crate) const WORDS_KEY: &str = "ext-wait";
const FACES: usize = 8;
const FACE: f32 = 96.0;

/// La place des gestes.
pub(crate) fn gestures() -> Div {
    let pills = GESTURES.iter().enumerate();
    div().flex().gap(px(10.0)).children(
        pills.map(|(index, width)| skeleton(("ext-wait-act", index), px(*width), px(GESTURE), theme::RADIUS_PILL)),
    )
}

/// Un intertitre à venir, à la hauteur d'un vrai.
fn heading(id: &'static str, width: f32) -> Div {
    let bar = skeleton(id, px(width), px(20.0), theme::RADIUS_MD);
    div()
        .relative()
        .text_scale(theme::title_at(TitleSize::D3, px(0.0)))
        .child("\u{a0}")
        .child(div().absolute().inset_0().flex().items_center().child(bar))
}

impl Pane {
    /// La ligne d'une accroche, vide : une fiche en a une au-dessus de son résumé, ou pas ; il n'en bouge pas.
    pub(crate) fn lead_line(&mut self, cx: &mut Context<Self>) -> Div {
        let line = self.text_node("ext-lead", "·", ViewTextStyle::Caption, ViewTone::Neutral, None, cx);
        line.invisible()
    }

    /// Le corps d'une fiche qui attend : son résumé s'il est su (`shown` : à l'écran, sinon sa place seule), sinon ses
    /// lignes, puis une rangée de visages.
    pub(crate) fn sheet_wait(&mut self, overview: Option<&str>, shown: bool, cx: &mut Context<Self>) -> Div {
        let lead = self.lead_line(cx);
        let words =
            match overview {
                Some(told) => self
                    .text_node(WORDS_KEY, told, ViewTextStyle::Body, ViewTone::Neutral, Some(4), cx)
                    .when(!shown, |words| words.invisible()),
                None => div().w_full().max_w(px(820.0)).flex().flex_col().children(
                    [("a", 1.0), ("b", 0.96), ("c", 0.58)].map(|(line, share)| {
                        let id = gpui::SharedString::from(format!("ext-wait-line-{line}"));
                        let bar = skeleton(id, px(820.0 * share), px(12.0), theme::RADIUS_SM);
                        div()
                            .h(px(24.0))
                            .max_w_full()
                            .overflow_hidden()
                            .flex()
                            .items_center()
                            .child(bar)
                    }),
                ),
            };
        let faces = (0..FACES).map(|index| skeleton(("ext-wait-face", index), px(FACE), px(FACE), theme::RADIUS_PILL));
        div()
            .relative()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(28.0))
            .children(bench::probe("ext.wait"))
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(SECTION_GAP)
                    .child(heading("ext-wait-words", 150.0))
                    .child(lead)
                    .child(words),
            )
            .child(
                div()
                    .w_full()
                    .pt(px(24.0))
                    .flex()
                    .flex_col()
                    .gap(SECTION_GAP)
                    .child(heading("ext-wait-row", 190.0))
                    .child(div().w_full().flex().gap(px(14.0)).overflow_hidden().children(faces)),
            )
    }
}
