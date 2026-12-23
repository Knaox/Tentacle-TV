//! Les gestes des écrans d'entrée : le bouton du kit (52 de haut, à la largeur de son libellé), son
//! ATTENTE (désactivé, l'anneau à côté), et le lien dans une phrase.
use gpui::{
    App, ClickEvent, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, prelude::*, px,
};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, spinner};
use tentacle_gpui_kit::{Icon, bench, theme};

type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AuthButtonKind {
    /// L'action principale : le dégradé.
    Primary,
    /// L'action secondaire.
    Secondary,
}

#[derive(IntoElement)]
pub struct AuthButton {
    id: SharedString,
    label: SharedString,
    icon: Option<Icon>,
    loading_label: Option<SharedString>,
    kind: AuthButtonKind,
    loading: bool,
    disabled: bool,
    on_click: Option<Click>,
}

impl AuthButton {
    pub fn new(id: &'static str, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            icon: None,
            loading_label: None,
            kind: AuthButtonKind::Primary,
            loading: false,
            disabled: false,
            on_click: None,
        }
    }

    pub fn kind(mut self, kind: AuthButtonKind) -> Self {
        self.kind = kind;
        self
    }

    pub fn icon(mut self, icon: Icon) -> Self {
        self.icon = Some(icon);
        self
    }

    /// Requête en cours : l'anneau, le libellé d'attente, le bouton désactivé.
    pub fn loading(mut self, loading: bool, label: impl Into<SharedString>) -> Self {
        self.loading = loading;
        self.loading_label = Some(label.into());
        self
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_click(mut self, handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static) -> Self {
        self.on_click = Some(Box::new(handler));
        self
    }
}

impl RenderOnce for AuthButton {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        let label = match (self.loading, self.loading_label) {
            (true, Some(waiting)) => waiting,
            _ => self.label,
        };
        let turning = self.loading.then(|| {
            spinner(
                SharedString::from(format!("{}-spin", self.id)),
                px(18.0),
                theme::palette().accent,
            )
        });
        let button = Button::new(self.id, label)
            .variant(match self.kind {
                AuthButtonKind::Primary => ButtonVariant::Solid,
                AuthButtonKind::Secondary => ButtonVariant::Soft,
            })
            .size(ButtonSize::Large)
            .disabled(self.disabled || self.loading)
            .when_some(self.icon, Button::icon)
            .when_some(self.on_click, |button, handler| {
                button.on_click(move |event, window, cx| handler(event, window, cx))
            });
        div()
            .flex()
            .flex_none()
            .items_center()
            .gap(px(12.0))
            .child(button)
            .children(turning)
    }
}

/// La ligne des boutons d'un formulaire (`.flex.wrap`, 8 de plus au-dessus).
pub fn actions() -> gpui::Div {
    div().mt(px(8.0)).flex().flex_wrap().items_center().gap(px(10.0))
}

/// Un lien dans une phrase (`a.key`) : la couleur vive, souligné au survol.
pub fn link(
    id: &'static str,
    label: impl Into<SharedString>,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .relative()
        .children(bench::probe(id))
        .flex_none()
        .font_weight(theme::WEIGHT_650)
        .text_color(theme::palette().accent)
        .cursor_pointer()
        .hover(|style| style.underline())
        .child(label.into())
        .on_click(on_click)
}

/// Une phrase discrète et son lien (« Vous avez une clé d'invitation ? Créer un compte »).
pub fn aside(text: impl Into<SharedString>, link: impl IntoElement) -> gpui::Div {
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_x(px(5.0))
        .text_size(px(15.0))
        .line_height(px(22.0))
        .text_color(theme::palette().text_tertiary)
        .child(text.into())
        .child(link)
}
