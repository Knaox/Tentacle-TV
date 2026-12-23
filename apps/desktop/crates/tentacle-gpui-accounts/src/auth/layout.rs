//! LA PORTÉE (`.gate` de la maquette) : le cadre commun des écrans d'entrée — le serveur, la connexion,
//! le code, l'inscription, l'oubli. À gauche le titre, sa phrase et le formulaire, au milieu de la
//! hauteur ; à droite la mascotte, plus haute que la fenêtre. Le formulaire défile s'il dépasse
//! (960 × 600, un message d'erreur, cinq serveurs trouvés) ; la mascotte, elle, ne bouge pas.
use gpui::{
    Animation, AnimationExt, AnyElement, App, Div, IntoElement, ParentElement, Pixels, SharedString, Styled, Window,
    div, prelude::*, px,
};
use tentacle_gpui_kit::components::{GreatMascot, TitleSize, great_mascot, title};
use tentacle_gpui_kit::paint::ambient::{self, Backdrop};
use tentacle_gpui_kit::{page, theme};

use super::language::language_toggle;

/// `grid-template-columns: 1fr 1.05fr`.
const LEFT_SHARE: f32 = 1.0 / 2.05;
/// `.gate form` : `max-width: 620px`, marge comprise ; `padding: 48px 0`.
const FORM: f32 = 620.0;
const BREATH: f32 = 48.0;
/// Une fenêtre basse : moins d'air autour, pour que tout tienne sans défiler.
const LOW: f32 = 720.0;
const BREATH_LOW: f32 = 24.0;
/// `gap: 16px`.
pub const GAP: f32 = 16.0;

pub struct AuthFrame {
    /// L'entrée rejoue quand cette clé change.
    pub key: &'static str,
    pub title: SharedString,
    pub subtitle: Option<SharedString>,
    /// Au-dessus du titre (l'avis de session expirée).
    pub header: Option<AnyElement>,
    pub body: AnyElement,
    /// Sous le formulaire : les liens secondaires.
    pub footer: Option<AnyElement>,
}

/// À dire dans le constructeur d'une page d'entrée : elle prend toute la fenêtre, sur les lumières du
/// thème — à pleine voix (`sk: MARQUE`), quand une page ordinaire le porte à demi.
pub fn enter_gate(cx: &mut App) {
    page::claim_bleed(cx);
    ambient::set_backdrop(Backdrop::Ours, cx);
    theme::film::show_skin(theme::live::theme(), cx);
}

/// La marge de gauche (`clamp(32px, 9vw, 150px)`).
pub fn gate_margin(window: &Window) -> Pixels {
    (window.viewport_size().width * 0.09).clamp(px(32.0), px(150.0))
}

/// Une fenêtre basse (960 × 600, la plus petite).
pub fn is_low(window: &Window) -> bool {
    window.viewport_size().height < px(LOW)
}

/// La largeur du formulaire dans cette fenêtre.
pub fn form_width(window: &Window) -> Pixels {
    let column = window.viewport_size().width * LEFT_SHARE;
    column.min(px(FORM)) - gate_margin(window)
}

/// `in .42s` : 10 points de montée et le fondu.
fn entrance(key: &'static str, block: Div, cx: &App) -> AnyElement {
    if page::entrances_blocked(cx) {
        return block.into_any_element();
    }
    block
        .relative()
        .with_animation(
            SharedString::from(format!("auth-enter-{key}")),
            Animation::new(theme::DURATION_SLOW).with_easing(theme::ease_out()),
            |block, t| block.opacity(t).top(px(10.0 * (1.0 - t))),
        )
        .into_any_element()
}

/// Les deux moitiés, et la langue en haut à droite : avant la connexion.
pub fn gate(key: &'static str, left: Div, window: &Window, cx: &App) -> Div {
    halves(key, left, great_mascot(), window, cx)
        .child(div().absolute().top(px(18.0)).right(px(20.0)).child(language_toggle()))
}

/// Ce qui se lit à gauche, la mascotte à droite. `left` prend la largeur du formulaire (`form_width`).
pub fn halves(key: &'static str, left: Div, mascot: GreatMascot, window: &Window, cx: &App) -> Div {
    let viewport = window.viewport_size();
    let column = viewport.width * LEFT_SHARE;
    let breath = if is_low(window) { BREATH_LOW } else { BREATH };
    div()
        .size_full()
        .relative()
        .overflow_hidden()
        .child(div().absolute().top_0().bottom_0().left(column).right_0().child(mascot))
        .child(
            div()
                .id("auth-scroll")
                .absolute()
                .top_0()
                .left_0()
                .bottom_0()
                .w(column)
                .overflow_y_scroll()
                .track_scroll(&page::scroll(cx))
                .child(
                    div()
                        .min_h_full()
                        .flex()
                        .flex_col()
                        .justify_center()
                        .pl(gate_margin(window))
                        .py(px(breath))
                        .child(entrance(key, left.w(form_width(window)), cx)),
                ),
        )
}

/// La phrase sous le titre (`.m`, 17).
pub fn lead(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(17.0))
        .line_height(px(25.0))
        .text_color(theme::palette().text_secondary)
        .child(text.into())
}

/// Le cadre entier, pour la page d'une étape.
pub fn auth_layout(frame: AuthFrame, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let width = form_width(window);
    let full = theme::title(TitleSize::D1, window).size;
    // Une fenêtre basse : un titre un cran plus petit, le formulaire tient sans défiler.
    let points = if is_low(window) { full * 0.84 } else { full };
    let left = div()
        .flex()
        .flex_col()
        .gap(px(GAP))
        .children(frame.header)
        .child(
            title(frame.title, TitleSize::D1)
                .points(points)
                .max_width(width)
                .lines(4),
        )
        .children(frame.subtitle.map(|subtitle| lead(subtitle).mb(px(10.0))))
        .child(frame.body)
        .children(frame.footer);
    gate(frame.key, left, window, cx)
}
