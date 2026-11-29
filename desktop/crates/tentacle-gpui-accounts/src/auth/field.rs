//! `AuthField.tsx` : le champ des écrans d'avant connexion — libellé TOUJOURS visible, 48 de haut,
//! pictogramme à gauche, aide et erreur dessous. L'habit est `.field` (`theme/overlays.css`) :
//! rayon 10, fond `--fill-subtle`, liseré intérieur de 1 ; au focus, l'anneau d'accent
//! (`inset 0 0 0 1.5px var(--accent), 0 0 0 3px rgba(accent, .22)`) ; refusé : 1,5 de `--status-error`.
use gpui::{
    AnyElement, App, Entity, Focusable, IntoElement, ParentElement, RenderOnce, Rgba, SharedString, Styled, Window,
    div, prelude::*, px,
};
use gpui_base::input::{Input, InputEditorStyle, InputState};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, bench, icon};

/// `font-mono` de Tailwind sous macOS (`ui-monospace` → SF Mono ; Menlo est sa suivante).
const MONO: &str = tentacle_gpui_kit::theme::FONT_MONO;

#[derive(IntoElement)]
pub struct AuthField {
    state: Entity<InputState>,
    probe: &'static str,
    label: SharedString,
    icon: Option<Icon>,
    hint: Option<SharedString>,
    error: Option<SharedString>,
    invalid: bool,
    mono: bool,
    /// Le champ nu de 40 (une recherche) : ni libellé, ni aide.
    compact: bool,
    trailing: Option<AnyElement>,
}

impl AuthField {
    /// Un champ de RECHERCHE (`.field` de 40, la loupe de 16 à gauche, `pl-10`), sans libellé.
    pub fn search(state: &Entity<InputState>, probe: &'static str) -> Self {
        let mut field = Self::new(state, probe, "").icon(Icon::MagnifyingGlass);
        field.compact = true;
        field
    }

    /// `probe` : le nom du champ pour le banc (`auth.field.<probe>`).
    pub fn new(state: &Entity<InputState>, probe: &'static str, label: impl Into<SharedString>) -> Self {
        Self {
            state: state.clone(),
            probe,
            label: label.into(),
            icon: None,
            hint: None,
            error: None,
            invalid: false,
            mono: false,
            compact: false,
            trailing: None,
        }
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// L'aide persistante sous le champ.
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// L'erreur propre au champ : liseré et message.
    pub fn error(mut self, error: Option<SharedString>) -> Self {
        self.error = error;
        self
    }

    /// Le liseré d'erreur seul (`aria-invalid`), le message étant dit ailleurs.
    pub fn invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// `font-mono tracking-wide` (la clé d'invitation).
    pub fn mono(mut self) -> Self {
        self.mono = true;
        self
    }

    /// À droite, DANS le champ (afficher / masquer le mot de passe).
    pub fn trailing(mut self, trailing: impl IntoElement) -> Self {
        self.trailing = Some(trailing.into_any_element());
        self
    }
}

/// Un liseré : un cadre de `width` points, débordant de `outset` autour du champ (GPUI peint une
/// ombre SOUS l'élément ; sous un fond translucide, elle se verrait au travers — d'où le cadre).
fn outline(outset: f32, width: f32, color: Rgba) -> gpui::Div {
    div()
        .absolute()
        .top(px(-outset))
        .left(px(-outset))
        .right(px(-outset))
        .bottom(px(-outset))
        .rounded(theme::RADIUS_MD + px(outset))
        .border(px(width))
        .border_color(color)
}

/// Les encres de la saisie, au schéma courant (l'invite à la tertiaire : elle se LIT).
fn editor_style() -> InputEditorStyle {
    let p = theme::palette();
    InputEditorStyle {
        foreground: p.text_primary.into(),
        muted_foreground: p.text_tertiary.into(),
        caret: p.text_primary.into(),
        selection: Rgba { a: 0.4, ..p.accent }.into(),
        ..InputEditorStyle::default()
    }
}

impl RenderOnce for AuthField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = theme::palette();
        self.state.update(cx, |state, _| state.set_editor_style(editor_style()));
        let focused = self.state.read(cx).focus_handle(cx).is_focused(window);
        let invalid = self.invalid || self.error.is_some();
        // `.field[aria-invalid]` est écrit APRÈS `.field:focus` : refusé, le liseré d'erreur
        // l'emporte même au focus.
        let rings = if invalid {
            vec![outline(0.0, 1.5, p.status_error)]
        } else if focused {
            vec![
                outline(3.0, 3.0, Rgba { a: 0.22, ..p.accent }),
                outline(0.0, 1.5, p.accent),
            ]
        } else {
            vec![outline(0.0, 1.0, p.border_subtle)]
        };
        let state = self.state.clone();
        let input = div()
            .id(SharedString::from(format!("auth-field-{}", self.probe)))
            .relative()
            .children(bench::probe(format!("auth.field.{}", self.probe)))
            .h(px(if self.compact { 40.0 } else { 48.0 }))
            .w_full()
            .flex()
            .items_center()
            .pl(px(match (self.icon.is_some(), self.compact) {
                (true, true) => 40.0,
                (true, false) => 44.0,
                _ => 16.0,
            }))
            .pr(px(if self.trailing.is_some() { 48.0 } else { 16.0 }))
            .rounded(theme::RADIUS_MD)
            .bg(p.fill_subtle)
            .children(rings)
            .text_size(px(14.0))
            .line_height(px(20.0))
            .text_color(p.text_primary)
            .cursor_text()
            .when(self.mono, |field| field.font_family(MONO))
            // Cliquer dans la marge du champ (le pictogramme) y pose le focus, comme un `input`.
            .on_click(move |_, window, cx| state.update(cx, |state, cx| state.focus(window, cx)))
            .children(self.icon.map(|glyph| {
                // 18 dans un champ de 48 (encre quaternaire), 16 dans une recherche de 40 (tertiaire).
                let (side, top, ink) = if self.compact {
                    (16.0, 12.0, p.text_tertiary)
                } else {
                    (18.0, 15.0, p.text_quaternary)
                };
                div()
                    .absolute()
                    .left(px(14.0))
                    .top(px(top))
                    .child(icon(glyph, px(side), ink))
            }))
            .child(div().flex_1().min_w_0().child(Input::new(&self.state)))
            .children(self.trailing.map(|trailing| {
                div()
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .right(px(4.0))
                    .flex()
                    .items_center()
                    .child(trailing)
            }));
        div()
            .flex()
            .flex_col()
            .children((!self.compact).then(|| {
                div()
                    .mb(px(6.0))
                    .text_size(px(13.0))
                    .line_height(px(19.5))
                    .font_weight(theme::WEIGHT_SEMIBOLD)
                    .text_color(p.text_secondary)
                    .child(self.label)
            }))
            .child(input)
            .children(self.error.map(|error| {
                div()
                    .mt(px(6.0))
                    .flex()
                    .items_start()
                    .gap(px(6.0))
                    .text_size(px(13.0))
                    .line_height(px(19.5))
                    .text_color(p.status_error_fg)
                    .child(
                        div()
                            .mt(px(1.0))
                            .child(icon(Icon::WarningCircle, px(15.0), p.status_error_fg)),
                    )
                    .child(error)
            }))
            .children(self.hint.map(|hint| {
                div()
                    .mt(px(6.0))
                    .text_size(px(12.0))
                    .line_height(px(19.5))
                    .text_color(p.text_tertiary)
                    .child(hint)
            }))
    }
}
