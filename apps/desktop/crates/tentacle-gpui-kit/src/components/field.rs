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
    AnyElement, App, BoxShadow, Div, Entity, Focusable, IntoElement, MouseDownEvent, ParentElement, Pixels, RenderOnce,
    Rgba, SharedString, Styled, Window, div, point, prelude::FluentBuilder, px,
};
pub use gpui_base::input::{InputEvent, InputState};

use crate::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};

/// Les couleurs d'un champ qui ne prend pas celles du thème (le chat de Watch Together).
#[derive(Clone, Copy, Debug)]
pub struct FieldLook {
    /// Le fond (`--fill2`).
    pub fill: Rgba,
    /// Le liseré au repos (aucun, d'office).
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
            fill: p.fill_medium,
            edge: gpui::transparent_black().into(),
            accent: p.accent,
            ink: p.text_primary,
        }
    }
}

/// Les coins d'un champ, d'une zone de texte, d'un sélecteur.
pub(super) const RADIUS: Pixels = px(14.0);

/// Le contour d'un champ : rien au repos, un trait de la couleur vive au focus, un trait d'erreur.
pub(super) fn outline(look: FieldLook, focused: bool, invalid: bool) -> Vec<BoxShadow> {
    let (color, width) = if invalid {
        (theme::palette().status_error, 1.5)
    } else if focused {
        (look.accent, 2.0)
    } else {
        (look.edge, 1.0)
    };
    vec![BoxShadow {
        color: color.into(),
        offset: point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: px(width),
        inset: true,
    }]
}

/// Le libellé au-dessus d'un champ (`.fld`).
pub(super) fn caption(label: SharedString) -> Div {
    div()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .font_weight(WEIGHT_SEMIBOLD)
        .text_color(theme::palette().text_primary)
        .child(label)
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
    invite: Option<Rgba>,
}

impl ThemedInput {
    pub fn new(state: &Entity<InputState>) -> Self {
        Self {
            state: state.clone(),
            invite: None,
        }
    }

    /// L'encre de l'invite, quand la tertiaire crierait (un champ à la taille d'un titre).
    pub fn invite(mut self, ink: Rgba) -> Self {
        self.invite = Some(ink);
        self
    }
}

impl RenderOnce for ThemedInput {
    fn render(self, _: &mut Window, cx: &mut App) -> impl IntoElement {
        let mut style = ink_style(theme::palette().text_primary);
        if let Some(invite) = self.invite {
            style.muted_foreground = invite.into();
        }
        self.state.update(cx, |state, _| state.set_editor_style(style));
        super::still_input::still_input(&self.state)
    }
}

#[derive(IntoElement)]
pub struct Field {
    state: Entity<InputState>,
    label: Option<SharedString>,
    invalid: bool,
    pill: bool,
    /// Dans un menu, à côté d'un bouton : 40 de haut, texte de 15.
    compact: bool,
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
            compact: false,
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

    /// Le petit champ d'un menu.
    pub fn compact(mut self) -> Self {
        self.compact = true;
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
        let focused = self.state.read(cx).focus_handle(cx).is_focused(window);
        // `.fld input` : 50 de haut, 0 × 16, coins de 14, un voile sans liseré ; focus : un trait de
        // la couleur vive ; invalide : un trait d'erreur.
        let look = self.look.unwrap_or_else(FieldLook::theme);
        project_ink(&self.state, look.ink, cx);
        let shadows = outline(look, focused, self.invalid);
        let (height, inset, size) = match (self.compact, self.pill) {
            (true, _) => (40.0, 12.0, 15.0),
            (_, true) => (44.0, 16.0, 16.0),
            _ => (50.0, 16.0, 16.0),
        };
        let radius = match (self.compact, self.pill) {
            (_, true) => theme::RADIUS_PILL,
            (true, _) => px(12.0),
            _ => RADIUS,
        };
        div()
            .flex()
            .flex_col()
            .gap(px(7.0))
            .children(self.label.map(caption))
            .child(
                div()
                    .w_full()
                    .h(px(height))
                    .pl(px(inset))
                    .pr(px(if self.suffix.is_some() { 7.0 } else { inset } + self.trailing_room))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .rounded(radius)
                    .bg(look.fill)
                    .shadow(shadows)
                    .text_size(px(size))
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(look.ink)
                    .child(super::input_tip::input_slot(&self.state, px(size), window, cx))
                    .when_some(self.suffix, |field, suffix| {
                        field.child(div().flex_none().child(suffix))
                    }),
            )
    }
}
