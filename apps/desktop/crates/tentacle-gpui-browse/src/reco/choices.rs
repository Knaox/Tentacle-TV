//! « OU BIEN » : les autres titres de la une, en vignettes au pied de la scène, à droite des gestes. Un clic
//! met le titre à la une. Montrées dès deux titres ; celle du titre montré porte l'anneau.
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

use gpui::{Bounds, Context, Div, Pixels, SharedString, canvas, div, prelude::*, px, size};
use tentacle_client::RecoSpotlightItem;
use tentacle_gpui_kit::components::tip;
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme::{self, WEIGHT_650};
use tentacle_gpui_kit::{bench, t};

use super::RecoPage;

/// La place de chaque vignette dans la fenêtre : celle d'où sort le décor choisi.
type Places = Rc<RefCell<HashMap<String, Bounds<Pixels>>>>;

const GAP: f32 = 10.0;
/// Une vignette : jamais plus large, jamais plus étroite (alors il y en a moins).
const WIDEST: f32 = 148.0;
const NARROWEST: f32 = 88.0;
/// La place des trois boutons, et l'air avant les vignettes.
const BUTTONS: f32 = 372.0;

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

/// L'affiche du même titre, quand sa vignette est un décor de Jellyfin (qu'il n'a peut-être pas).
fn poster_of(item: &RecoSpotlightItem) -> Option<String> {
    let url = item.thumb_url.as_ref()?;
    url.contains("/Images/Backdrop")
        .then(|| url.replace("/Images/Backdrop", "/Images/Primary"))
}

pub(super) fn strip(
    choices: &[RecoSpotlightItem],
    selected: &str,
    content: f32,
    places: &Places,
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
            let (key, places, at) = (item.key.clone(), places.clone(), item.key.clone());
            let place = canvas(
                move |bounds, _, _| {
                    places.borrow_mut().insert(at.clone(), bounds);
                },
                |_, _, _, _| {},
            );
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
                .child(place.absolute().inset_0())
                .flex_none()
                .w(px(width))
                .h(px(height))
                .rounded(px(9.0))
                .bg(p.surface_2)
                .cursor_pointer()
                .tooltip(tip(item.title.clone()))
                .when(!chosen, |thumb| thumb.opacity(0.78).hover(|style| style.opacity(1.0)))
                // Visée, son grand décor vient déjà : il sortira de sa vignette à l'image du clic.
                .on_hover({
                    let url = item.backdrop_url.clone();
                    cx.listener(move |page, hovered: &bool, window, cx| {
                        if let Some(url) = url.as_deref().filter(|_| *hovered) {
                            let scale = window.scale_factor();
                            page.decor.update(cx, |decor, cx| decor.expect(url, scale, cx));
                        }
                    })
                })
                .on_click(cx.listener(move |page, _, _, cx| page.pick(key.clone(), cx)))
                // Sans décor chez Jellyfin, l'affiche posée dessous paraît.
                .children(poster_of(item).map(|url| {
                    div().absolute().inset_0().child(
                        ImageBox::new(SharedString::from(format!("spotlight-poster-{}", item.key)), Some(url))
                            .display_size(size(px(width), px(height)))
                            .rounded(px(9.0)),
                    )
                }))
                .child(
                    ImageBox::new(
                        SharedString::from(format!("spotlight-thumb-{}", item.key)),
                        item.thumb_url.clone(),
                    )
                    .placeholder(Placeholder::None)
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
    use super::{WIDEST, fit};

    #[test]
    fn five_choices_fit_beside_the_buttons_and_a_small_window_shows_fewer() {
        assert_eq!(fit(1132.0, 5), (5, 144.0));
        let (count, width) = fit(790.0, 5);
        assert!((2..5).contains(&count) && width >= 88.0, "{count} {width}");
        assert_eq!(fit(2000.0, 5), (5, WIDEST));
        assert_eq!(fit(300.0, 5).0, 0);
    }
}
