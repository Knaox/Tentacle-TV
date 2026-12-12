//! Le CHAMP de saisie : le comportement de `gpui-base` (IME, touches mortes, annulation, sélection,
//! masque du mot de passe), l'habillage à nous.
//!
//! ```ignore
//! let state = cx.new(|cx| InputState::new(window, cx).placeholder(t!("auth:serverUrl")));
//! cx.subscribe_in(&state, window, |this, _, event: &InputEvent, _, cx| {
//!     if let InputEvent::PressEnter { .. } = event { this.submit(cx) } // Entrée = UN envoi
//! });
//! Field::new(&state).label(t!("auth:server")).invalid(self.refused.is_some())
//! // Le chat de Watch Together : en pilule, à ses couleurs ; un mot de passe : l'œil en suffixe.
//! Field::new(&message).pill().look(FieldLook { fill, edge, accent, ink })
//! Field::new(&secret).suffix(IconButton::new("eye", Icon::Eye).size(ButtonSize::Small))
//! ```
use gpui::{
    AnyElement, App, Entity, Focusable, IntoElement, MouseDownEvent, ParentElement, RenderOnce, Rgba, SharedString,
    Styled, Window, div, prelude::FluentBuilder, px,
};
pub use gpui_base::input::{InputEvent, InputState};

use crate::theme::{self, WEIGHT_MEDIUM};

/// Les couleurs d'un champ qui ne prend pas celles du thème (le chat de Watch Together).
#[derive(Clone, Copy, Debug)]
pub struct FieldLook {
    /// Le fond (`--fill-subtle` du thème).
    pub fill: Rgba,
    /// Le liseré au repos (`--border-subtle`).
    pub edge: Rgba,
    /// Le liseré et le halo du focus (`--accent`).
    pub accent: Rgba,
    /// Le texte (`--text-primary`).
    pub ink: Rgba,
}

impl FieldLook {
    /// L'habit du thème.
    pub fn theme() -> Self {
        let p = theme::palette();
        Self {
            fill: p.fill_subtle,
            edge: p.border_subtle,
            accent: p.accent,
            ink: p.text_primary,
        }
    }
}

/// Les encres de la saisie, projetées au rendu (H-27) : le kit n'installe pas de thème `gpui_base`, dont
/// le défaut est CLAIR (`foreground` presque noir) — le curseur d'un champ sombre était noir, invisible.
/// Texte et curseur à `ink`, invite à la tertiaire, sélection à l'accent (celles de la connexion).
pub(super) fn ink_style(ink: Rgba) -> gpui_base::input::InputEditorStyle {
    let p = theme::palette();
    gpui_base::input::InputEditorStyle {
        foreground: ink.into(),
        muted_foreground: p.text_tertiary.into(),
        caret: ink.into(),
        selection: Rgba { a: 0.4, ..p.accent }.into(),
        ..Default::default()
    }
}

pub(super) fn project_ink(state: &Entity<InputState>, ink: Rgba, cx: &mut App) {
    let style = ink_style(ink);
    state.update(cx, |state, _| state.set_editor_style(style));
}

/// Le geste d'une pilule qui CONTIENT un champ (`ThemedInput`) : tout appui sur elle — l'icône, les
/// marges — donne le focus au champ, qui n'a que la hauteur d'une ligne (12/12 : « la recherche n'a
/// pas d'effet au clic »). `prevent_default` : sans lui, un parent focalisable reprend le focus.
pub fn focus_on_press(state: &Entity<InputState>) -> impl Fn(&MouseDownEvent, &mut Window, &mut App) + 'static {
    let state = state.clone();
    move |_, window, cx| {
        state.update(cx, |state, cx| state.focus(window, cx));
        window.prevent_default();
    }
}

/// L'`Input` de `gpui-base` NU, pour une pilule que la page dessine elle-même (la recherche, sa
/// palette, les champs d'Octave) : les encres du thème y sont projetées comme dans `Field` — posé
/// sans elles, son curseur prenait le noir du thème clair de `gpui-base` et ne se voyait pas sur
/// un fond sombre (« on ne sait pas qu'on peut taper »).
#[derive(IntoElement)]
pub struct ThemedInput {
    state: Entity<InputState>,
}

impl ThemedInput {
    pub fn new(state: &Entity<InputState>) -> Self {
        Self { state: state.clone() }
    }
}

impl RenderOnce for ThemedInput {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        project_ink(&self.state, theme::palette().text_primary, cx);
        gpui_base::input::Input::new(&self.state)
    }
}

#[derive(IntoElement)]
pub struct Field {
    state: Entity<InputState>,
    label: Option<SharedString>,
    invalid: bool,
    pill: bool,
    look: Option<FieldLook>,
    suffix: Option<AnyElement>,
    /// Une marge droite réservée en plus (`data-counting` → `padding-right` : le compte des caractères
    /// posé dans le champ ne chevauche plus le texte).
    trailing_room: f32,
}

impl Field {
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            label: None,
            invalid: false,
            pill: false,
            look: None,
            suffix: None,
            trailing_room: 0.0,
        }
    }

    /// En pilule (`.field-pill` : `--radius-pill`).
    pub fn pill(mut self) -> Self {
        self.pill = true;
        self
    }

    /// D'autres couleurs que celles du thème.
    pub fn look(mut self, look: FieldLook) -> Self {
        self.look = Some(look);
        self
    }

    /// Un élément au bout du champ, DANS sa boîte (l'œil d'un mot de passe) : le texte s'arrête avant.
    /// Réserve `room` points à droite du texte (un compte des caractères posé par-dessus le champ).
    pub fn trailing_room(mut self, room: f32) -> Self {
        self.trailing_room = room.max(0.0);
        self
    }

    pub fn suffix(mut self, suffix: impl IntoElement) -> Self {
        self.suffix = Some(suffix.into_any_element());
        self
    }

    pub fn label(mut self, label: impl Into<SharedString>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Le liseré d'erreur (la raison se dit à côté, par sa clé i18n).
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }
}

impl RenderOnce for Field {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = theme::palette();
        let focused = self.state.read(cx).focus_handle(cx).is_focused(window);
        // `.field` : 40 de haut, 0 × 14, rayon md, `--fill-subtle`, liseré `--border-subtle` ;
        // focus : liseré d'accent de 1,5 et halo d'accent à 0,22 ; invalide : liseré d'erreur.
        let look = self.look.unwrap_or_else(FieldLook::theme);
        project_ink(&self.state, look.ink, cx);
        let (edge, width) = if self.invalid {
            (p.status_error, 1.5)
        } else if focused {
            (look.accent, 1.5)
        } else {
            (look.edge, 1.0)
        };
        let ring = |spread: f32, color: gpui::Rgba, inset: bool| theme::ShadowLayer {
            x: 0.0,
            y: 0.0,
            blur: 0.0,
            spread,
            color,
            inset,
        };
        let mut shadows = vec![ring(width, edge, true)];
        if focused && !self.invalid {
            shadows.push(ring(3.0, gpui::Rgba { a: 0.22, ..look.accent }, false));
        }
        div()
            .flex()
            .flex_col()
            .gap(px(6.0))
            .children(self.label.map(|label| {
                div()
                    .text_size(px(13.0))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(p.text_secondary)
                    .child(label)
            }))
            .child(
                div()
                    .w_full()
                    .h(px(40.0))
                    .pl(px(14.0))
                    .pr(px(if self.suffix.is_some() { 4.0 } else { 14.0 } + self.trailing_room))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .rounded(if self.pill {
                        theme::RADIUS_PILL
                    } else {
                        theme::RADIUS_MD
                    })
                    .bg(look.fill)
                    .shadow(theme::box_shadow(&shadows))
                    .text_size(px(14.0))
                    .text_color(look.ink)
                    .child(super::input_tip::input_slot(&self.state, px(14.0), window, cx))
                    .when_some(self.suffix, |field, suffix| {
                        field.child(div().flex_none().child(suffix))
                    }),
            )
    }
}
