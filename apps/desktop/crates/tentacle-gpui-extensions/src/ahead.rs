//! LES IMAGES D'AVANCE : une vue vient d'être lue avant qu'on l'ouvre, ses premières images partent aussitôt, après
//! celles de l'écran — décodées hors du fil de l'interface, à la taille où elles se montreront quand elle est connue.
use gpui::{App, Pixels, Size, Window, px, size};
use tentacle_client::{ViewDocument, ViewImage, ViewNode};
use tentacle_gpui_kit::images;

use crate::media;
use crate::nodes::{POSTER, coming_size};
use crate::pane::seeded::hero_size;
use crate::seed::Seed;

/// Les affiches d'une page préparées d'avance : une rangée.
const POSTERS: usize = 8;

/// Une image, et la taille où elle se montrera (`None` : elle se mesure une fois la page posée).
type Wanted<'a> = (&'a ViewImage, Option<Size<Pixels>>);

fn of_header<'a>(node: &'a ViewNode, hero: Size<Pixels>) -> Vec<Wanted<'a>> {
    let ViewNode::Header { image, backdrop, .. } = node else {
        return Vec::new();
    };
    let backdrop = backdrop.iter().map(|image| (image, Some(hero)));
    let poster = image
        .iter()
        .map(|image| (image, Some(size(px(POSTER.0), px(POSTER.1)))));
    backdrop.chain(poster).collect()
}

/// Les tailles connues d'avance : l'en-tête d'une fiche, la scène d'une page.
#[derive(Clone, Copy)]
struct Sizes {
    hero: Size<Pixels>,
    scene: Size<Pixels>,
}

/// Les images que l'œil verra d'abord : la scène ou l'en-tête, puis la première rangée. PUR, testé.
fn first_images(body: &[ViewNode], sizes: Sizes) -> Vec<Wanted<'_>> {
    let mut wanted = Vec::new();
    let mut rows = 0;
    for node in body {
        match node {
            ViewNode::Header { .. } => wanted.extend(of_header(node, sizes.hero)),
            ViewNode::Carousel { slides } => {
                let first = slides
                    .first()
                    .and_then(|slide| slide.backdrop.as_ref().or(slide.poster.as_ref()));
                wanted.extend(first.map(|image| (image, Some(sizes.scene))));
            }
            ViewNode::Section { children, .. } => {
                let inner = first_images(children, sizes);
                rows += usize::from(!inner.is_empty());
                wanted.extend(inner);
            }
            ViewNode::Grid { items, .. } => {
                rows += 1;
                wanted.extend(
                    items
                        .iter()
                        .filter_map(|item| item.image.as_ref())
                        .take(POSTERS)
                        .map(|image| (image, None)),
                );
            }
            _ => {}
        }
        if rows > 0 {
            break;
        }
    }
    wanted
}

fn send(wanted: Vec<Wanted<'_>>, scale: f32, cx: &mut App) {
    for (image, shown) in wanted {
        let Some(url) = media::shown_url(image, cx) else {
            continue;
        };
        match shown {
            Some(shown) => images::warm_at(&url, shown, scale, cx),
            None => images::fetch_ahead(url, cx),
        }
    }
}

/// Fait `run` avec la fenêtre de l'app ; rien pendant qu'elle se dessine.
fn with_window(cx: &mut App, run: impl FnOnce(&mut Window, &mut App)) {
    let window = cx.active_window().or_else(|| cx.windows().first().copied());
    if let Some(window) = window {
        let _ = window.update(cx, |_, window, cx| run(window, cx));
    }
}

/// Prépare les premières images de cette vue.
pub fn prepare(view: &ViewDocument, cx: &mut App) {
    with_window(cx, |window, cx| {
        let sizes = Sizes {
            hero: hero_size(window, cx),
            scene: coming_size(window),
        };
        send(first_images(&view.body, sizes), window.scale_factor(), cx);
    });
}

/// Prépare ce qu'une fiche semée montrera dans l'image du clic.
pub fn prepare_seed(seed: &Seed, cx: &mut App) {
    // Une affiche qui tient lieu de fond se décode petite et floutée : rien à préparer.
    let doc = seed.doc.clone();
    let soft = seed.soft;
    with_window(cx, |window, cx| {
        let hero = hero_size(window, cx);
        let mut wanted = doc.body.first().map(|node| of_header(node, hero)).unwrap_or_default();
        if soft && !wanted.is_empty() {
            wanted.remove(0);
        }
        send(wanted, window.scale_factor(), cx);
    });
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    fn image(name: &str) -> serde_json::Value {
        json!({ "url": format!("https://images.test/{name}.jpg"), "auth": false, "alt": null })
    }

    #[test]
    fn a_page_prepares_its_scene_and_one_row() {
        let item = |id: usize| {
            json!({ "id": id.to_string(), "title": "x", "subtitle": null, "image": image(&id.to_string()), "badges": [],
                "band": null, "lines": [], "logos": [], "progress": null, "rating": null, "subject": null, "open": null,
                "primary": null, "actions": [] })
        };
        let items: Vec<_> = (0..20).map(item).collect();
        let row = json!({ "kind": "section", "title": "R", "subtitle": null, "collapsed": null, "actions": [], "icon": null,
            "children": [{ "kind": "grid", "layout": "poster", "row": true, "total": null, "items": items, "empty": null,
                "more": null, "select": null, "see_all": null }] });
        let slide = json!({ "id": "s", "eyebrow": null, "title": "S", "subtitle": null, "text": null, "backdrop": image("scene"),
            "poster": null, "badges": [], "subject": null, "open": null, "actions": [] });
        let body: Vec<ViewNode> =
            serde_json::from_value(json!([{ "kind": "carousel", "slides": [slide] }, row, row])).expect("un corps");
        let sizes = Sizes {
            hero: size(px(1024.0), px(560.0)),
            scene: size(px(1920.0), px(900.0)),
        };
        let wanted = first_images(&body, sizes);
        assert_eq!(
            wanted.len(),
            1 + POSTERS,
            "la scène, puis une rangée, jamais les suivantes"
        );
        assert!(wanted[0].0.url.ends_with("scene.jpg") && wanted[0].1 == Some(sizes.scene));
    }
}
