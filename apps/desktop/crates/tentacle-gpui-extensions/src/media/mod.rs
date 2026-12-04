//! Les IMAGES et les LOGOS d'une vue. Une image servie par l'extension (`auth` : un chemin du
//! serveur, sous la racine de l'extension) attend son adresse affichable du moteur (`sources`) ;
//! une image d'un hôte déclaré (`imageHosts`) se charge telle quelle. Toutes passent par la boîte
//! d'image du kit : chargement à l'approche, décodage plafonné, fondu.
pub mod sources;

use gpui::{App, Div, ElementId, Pixels, Size, div, prelude::*, px};
use tentacle_client::{ViewImage, ViewLogo};
use tentacle_gpui_kit::components;
use tentacle_gpui_kit::images::ImageBox;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};

/// L'adresse à charger pour cette image, si elle est connue (une image de l'extension se demande).
pub fn shown_url(image: &ViewImage, cx: &mut App) -> Option<String> {
    if image.auth {
        sources::resolve(&image.url, cx)
    } else {
        Some(image.url.clone())
    }
}

/// La boîte d'une image de vue, à la taille affichée ; elle remplit son parent.
pub fn image_box(id: impl Into<ElementId>, image: &ViewImage, size: Size<Pixels>, cx: &mut App) -> ImageBox {
    ImageBox::new(id, shown_url(image, cx)).display_size(size)
}

/// La boîte d'un DÉCOR pleine largeur (bannière, en-tête) : décodé à la taille MESURÉE de sa boîte,
/// qui suit la fenêtre — jamais à une taille annoncée d'avance, qui l'étirait (L-11).
pub fn fill_box(id: impl Into<ElementId>, image: &ViewImage, cx: &mut App) -> ImageBox {
    ImageBox::new(id, shown_url(image, cx))
}

/// Les initiales d'un logo sans image (deux lettres au plus).
pub fn initials(label: &str) -> String {
    label
        .chars()
        .filter(|c| !c.is_whitespace())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}

/// Un logo de `side` points : son image, sinon ses initiales sur une pastille ; son nom en infobulle.
pub fn logo(key: &str, logo: &ViewLogo, side: f32, cx: &mut App) -> gpui::Stateful<Div> {
    let p = theme::palette();
    let radius = px((side * 0.25).round());
    let frame = div()
        .id(ElementId::Name(format!("ext-{key}").into()))
        .flex_none()
        .size(px(side))
        .rounded(radius)
        .overflow_hidden()
        .tooltip(components::tip(logo.label.clone()));
    match &logo.image {
        Some(image) => frame.child(
            image_box(
                ElementId::Name(format!("ext-{key}-img").into()),
                image,
                gpui::size(px(side), px(side)),
                cx,
            )
            .rounded(radius),
        ),
        None => frame
            .flex()
            .items_center()
            .justify_center()
            .bg(p.fill_medium)
            .text_color(p.text_secondary)
            .text_size(px((side * 0.42).round()))
            .font_weight(WEIGHT_SEMIBOLD)
            .child(initials(&logo.label)),
    }
}

/// Des logos (plateformes) : `shown` montrés, puis « +N ».
pub fn logos(key: &str, list: &[ViewLogo], side: f32, shown: usize, cx: &mut App) -> Option<Div> {
    if list.is_empty() {
        return None;
    }
    let p = theme::palette();
    let rest = list.len().saturating_sub(shown);
    let mut row = div().flex().items_center().gap(px(4.0));
    for (index, item) in list.iter().take(shown).enumerate() {
        row = row.child(logo(&format!("{key}-logo-{index}"), item, side, cx));
    }
    if rest > 0 {
        row = row.child(
            div()
                .text_size(px(11.0))
                .text_color(p.text_tertiary)
                .child(format!("+{rest}")),
        );
    }
    Some(row)
}

#[cfg(test)]
mod tests {
    use super::initials;

    #[test]
    fn a_logo_without_an_image_shows_its_initials() {
        assert_eq!(initials("Netflix"), "NE");
        assert_eq!(initials("é t"), "ÉT");
        assert_eq!(initials(""), "");
    }
}
