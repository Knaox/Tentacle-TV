//! LA TÊTE D'UNE PAGE de titres (`.bigcount`, `.head`) : son nom en très grand, ses nombres, ses gestes à
//! droite. Une bibliothèque dit ses nombres à côté de son nom, une liste dessous. Pas de décor : les affiches
//! sont la couleur de la page.
use gpui::{AnyElement, Div, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::{page, theme};

/// La largeur du contenu : la page moins ses marges.
pub fn content_width(window: &Window) -> f32 {
    f32::from(page::width(window) - page::PAD_LEFT - page::PAD_RIGHT)
}

/// Le contenu d'une page, sous le bouton de retour et entre ses marges.
pub fn content() -> Div {
    div().pt(page::TOP).pl(page::PAD_LEFT).pr(page::PAD_RIGHT)
}

/// La largeur d'une lettre de la condensée, au plus, en parts du corps.
const LETTER: f32 = 0.5;

/// Le corps du nom d'une bibliothèque (`clamp(60px, 9vw, 150px)`).
fn points(window: &Window) -> f32 {
    (f32::from(window.viewport_size().width) * 0.09).clamp(60.0, 150.0)
}

/// La hauteur de la tête d'une bibliothèque, avant même qu'elle soit posée : de quoi choisir les affiches du
/// premier écran.
pub fn height(window: &Window) -> f32 {
    points(window) * 0.84
}

fn lines(facts: Vec<String>) -> Div {
    div()
        .flex_none()
        .pb(px(10.0))
        .text_size(px(16.0))
        .line_height(px(24.0))
        .text_color(theme::palette().text_secondary)
        .children(facts.into_iter().map(|line| div().child(line)))
}

/// La tête d'une bibliothèque : `facts`, une ligne chacune.
pub fn library_heading(name: String, facts: Vec<String>, action: Option<AnyElement>, window: &Window) -> Div {
    // Les nombres restent à côté du nom ; un nom interminable rapetisse, puis passe à la ligne.
    let room = content_width(window) * 0.62;
    // Un titre à qui l'on dit sa place la prend toute : un nom court n'a que ses lettres.
    let corps = points(window);
    let short = name.chars().count() as f32 * corps * LETTER < room;
    let heading = title(name, TitleSize::D0)
        .points(px(corps))
        .color(theme::palette().text_primary);
    let heading = if short {
        heading.lines(1)
    } else {
        heading.max_width(px(room)).lines(2)
    };
    let words = div()
        .min_w_0()
        .flex_1()
        .flex()
        // À côté d'un nom long, il n'y a plus la place : les nombres passent dessous, jamais sous le bouton.
        .map(|words| {
            if short {
                words.items_end().gap_x(px(22.0))
            } else {
                words.flex_col().gap(px(10.0))
            }
        })
        .child(div().flex_none().child(heading))
        .child(lines(facts));
    div()
        .min_h(px(height(window)))
        .flex()
        .items_end()
        .justify_between()
        .gap(px(20.0))
        .child(words)
        .children(action.map(|action| div().flex_none().child(action)))
}

/// La tête d'une liste : son nom (D1), sa phrase dessous, ses gestes à droite.
pub fn list_heading(name: String, line: String, actions: AnyElement, window: &Window) -> Div {
    let words = div()
        .min_w_0()
        .flex_1()
        .child(
            title(name, TitleSize::D1)
                .max_width(px(content_width(window) * 0.56))
                .lines(2)
                .color(theme::palette().text_primary),
        )
        .child(
            div()
                .mt(px(12.0))
                .max_w(px(620.0))
                .min_h(px(24.0))
                .text_size(px(16.0))
                .line_height(px(24.0))
                .text_color(theme::palette().text_secondary)
                .child(line),
        );
    div()
        .flex()
        .items_end()
        .justify_between()
        .gap(px(20.0))
        .child(words)
        .child(actions)
}
