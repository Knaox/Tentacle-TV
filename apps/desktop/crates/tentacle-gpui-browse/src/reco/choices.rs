//! « OU BIEN » : les autres titres de la une, en vignettes au pied de la scène, à droite des gestes. Un clic
//! met le titre à la une. Montrées dès deux titres ; celle du titre montré porte l'anneau.
use gpui::{Context, Div, SharedString, div, prelude::*, px, size};
use tentacle_client::RecoSpotlightItem;
use tentacle_gpui_kit::components::tip;
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, WEIGHT_650};
use tentacle_gpui_kit::{bench, t};

use super::RecoPage;

const GAP: f32 = 10.0;
/// Une vignette : jamais plus large, jamais plus étroite (alors il y en a moins).
const WIDEST: f32 = 148.0;
const NARROWEST: f32 = 88.0;
/// La place des trois boutons, et l'air avant les vignettes.
const BUTTONS: f32 = 350.0;

/// `(combien de vignettes, leur largeur)` dans une page de cette largeur utile. PUR.
fn fit(content: f32, count: usize) -> (usize, f32) {
    let room = (content - BUTTONS).max(0.0);
    let most = ((room + GAP) / (NARROWEST + GAP)).floor() as usize;
    let count = count.min(most);
    if count == 0 {
        return (0, 0.0);
    }
    let width = (room - GAP * (count - 1) as f32) / count as f32;
    (count, width.min(WIDEST).floor())
}

pub(super) fn strip(
    choices: &[RecoSpotlightItem],
    selected: &str,
    content: f32,
    cx: &mut Context<RecoPage>,
) -> Option<Div> {
    let (count, width) = fit(content, choices.len());
    if count < 2 {
        return None;
    }
    let p = theme::palette();
    let height = (width * 9.0 / 16.0).round();
    let thumbs: Vec<_> = choices
        .iter()
        .take(count)
        .map(|item| {
            let chosen = item.key == selected;
            let name = SharedString::from(format!("reco.spotlight.pick.{}", item.key));
            let key = item.key.clone();
            // L'anneau, à trois points de l'image, comme la vignette choisie de l'accueil.
            let ring = |color: gpui::Rgba| {
                div()
                    .absolute()
                    .top(px(-5.0))
                    .left(px(-5.0))
                    .w(px(width + 10.0))
                    .h(px(height + 10.0))
                    .rounded(px(13.0))
                    .border_2()
                    .border_color(color)
            };
            div()
                .id(name.clone())
                .relative()
                .children(bench::probe(name))
                .flex_none()
                .w(px(width))
                .h(px(height))
                .rounded(px(9.0))
                .bg(p.surface_2)
                .cursor_pointer()
                .tooltip(tip(item.title.clone()))
                .when(!chosen, |thumb| thumb.opacity(0.78).hover(|style| style.opacity(1.0)))
                .on_click(cx.listener(move |page, _, _, cx| page.pick(key.clone(), cx)))
                .child(
                    ImageBox::new(
                        SharedString::from(format!("spotlight-thumb-{}", item.key)),
                        item.thumb_url.clone(),
                    )
                    .display_size(size(px(width), px(height)))
                    .rounded(px(9.0)),
                )
                .children(chosen.then(|| ring(p.accent)))
        })
        .collect();
    Some(
        div()
            .flex_none()
            .mb(px(2.0))
            .child(
                div()
                    .mb(px(10.0))
                    .text_size(px(14.0))
                    .line_height(px(20.0))
                    .font_weight(WEIGHT_650)
                    .text_color(p.text_secondary)
                    .child(t!("reco:spotlightAlternatives")),
            )
            .child(div().flex().gap(px(GAP)).children(thumbs)),
    )
}

#[cfg(test)]
mod tests {
    use super::fit;

    #[test]
    fn five_choices_fit_beside_the_buttons_and_a_small_window_shows_fewer() {
        assert_eq!(fit(1140.0, 5), (5, 148.0));
        let (count, width) = fit(790.0, 5);
        assert!((2..5).contains(&count) && width >= 88.0, "{count} {width}");
        assert_eq!(fit(300.0, 5).0, 0);
    }
}
