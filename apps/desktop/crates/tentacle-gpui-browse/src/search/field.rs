//! LE CHAMP de la page de recherche : la saisie EST le titre de la page, à la taille d'une affiche. Une
//! saisie longue rapetisse pour tenir ; la croix, au bout, l'efface.
use gpui::{App, ClickEvent, Div, Entity, FontWeight, Window, div, prelude::*, px};
use gpui_base::input::InputState;
use tentacle_gpui_kit::components::{ButtonSize, ButtonVariant, IconButton, ThemedInput, focus_on_press};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, i18n};

/// Le corps du champ (`clamp(70px, 12vw, 200px)`).
const FLUID: (f32, f32, f32) = (70.0, 0.12, 200.0);
/// La largeur d'une lettre de l'étroite, en parts de son corps : de quoi tenir sans mesurer.
const LETTER: f32 = 0.43;
const SMALLEST: f32 = 40.0;

/// Le corps de la saisie : celui de la fenêtre, réduit quand `letters` n'y tiennent plus. PUR.
fn body(viewport: f32, room: f32, letters: usize) -> f32 {
    let (low, share, high) = FLUID;
    let full = (viewport * share).clamp(low, high);
    let fits = room / (letters.max(1) as f32 * LETTER);
    full.min(fits).max(SMALLEST).round()
}

/// Le champ ; `room` : la largeur utile de la page.
pub fn field(
    input: &Entity<InputState>,
    room: f32,
    window: &Window,
    cx: &App,
    on_clear: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Div {
    let letters = input.read(cx).value().chars().count();
    let filled = letters > 0;
    let viewport = f32::from(window.viewport_size().width);
    // La place de la croix, toujours tenue : la saisie ne saute pas à la première lettre.
    let size = body(viewport, room - 72.0, letters.max(8));
    let family = theme::title_family(px(size));
    let tall = body(viewport, room - 72.0, 8);
    div()
        .relative()
        .children(bench::probe("search-field"))
        .on_mouse_down(gpui::MouseButton::Left, focus_on_press(input))
        .flex()
        .items_center()
        .gap(px(20.0))
        // La hauteur de la page ne bouge pas quand une saisie longue rapetisse.
        .h(px((tall * 1.12).round()))
        .cursor_text()
        .child(
            div()
                .flex_1()
                .min_w_0()
                .font_family(family)
                .font_weight(FontWeight::EXTRA_BOLD)
                .text_size(px(size))
                .line_height(px((size * 1.12).round()))
                .text_color(theme::palette().text_primary)
                .child(ThemedInput::new(input).invite(gpui::Rgba {
                    a: 0.4,
                    ..theme::palette().text_quaternary
                })),
        )
        .children(filled.then(|| {
            IconButton::new("search.clear", Icon::XBold)
                .variant(ButtonVariant::Soft)
                .size(ButtonSize::Large)
                .title(i18n::tr("search:clear"))
                .on_click(on_clear)
        }))
}

#[cfg(test)]
mod tests {
    use super::body;

    #[test]
    fn a_short_word_is_a_poster_and_a_long_one_still_fits() {
        assert_eq!(body(1440.0, 1070.0, 2), 173.0);
        let long = body(1440.0, 1070.0, 30);
        assert!(long < 90.0 && long * 30.0 * super::LETTER <= 1080.0, "{long}");
        assert_eq!(body(960.0, 740.0, 200), super::SMALLEST);
    }
}
