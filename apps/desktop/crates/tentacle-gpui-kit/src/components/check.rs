//! LA CASE À COCHER, une seule pour toute l'app : la case (20, coins de 6), le rond d'un choix unique, la
//! pastille posée sur une AFFICHE, la marque d'une ligne de menu, et la LIGNE à cocher entière. Une zone ne
//! redessine jamais une case : il y en avait sept, de sept tailles.
//!
//! ```ignore
//! CheckRow::new("libraries.all", t!("familyWeb:libraries.all"), on).hint(t!("…")).on_click(cx.listener(…))
//! check(on)                 // la case seule, dans une ligne déjà faite
//! check_over_image(on)      // sur une affiche, claire ou sombre
//! ```
use gpui::{
    AnyElement, App, ClickEvent, Div, ElementId, IntoElement, RenderOnce, SharedString, Window, div, prelude::*, px,
};

use crate::theme;
use crate::{Icon, icon};

fn mark(side: f32) -> Div {
    div().size(px(side)).flex_none().flex().items_center().justify_center()
}

/// La case : vide, un trait ; cochée, pleine de la couleur vive, la coche à son encre.
pub fn check(checked: bool) -> Div {
    let p = theme::palette();
    let base = mark(20.0).rounded(theme::RADIUS_SM);
    if checked {
        base.bg(p.accent).child(icon(Icon::CheckBold, px(13.0), p.on_accent))
    } else {
        base.border_2().border_color(p.fill_strong)
    }
}

/// Le rond d'un choix UNIQUE parmi plusieurs.
pub fn radio(checked: bool) -> Div {
    let p = theme::palette();
    let base = mark(20.0).rounded(theme::RADIUS_PILL).border_2();
    if checked {
        base.border_color(p.accent)
            .child(div().size(px(10.0)).rounded(theme::RADIUS_PILL).bg(p.accent))
    } else {
        base.border_color(p.fill_strong)
    }
}

/// La pastille de sélection posée sur une image : lisible sur une affiche claire comme sur une sombre.
pub fn check_over_image(checked: bool) -> Div {
    let p = theme::palette();
    let white = theme::hex(0xFFFFFF);
    let base = mark(26.0).rounded(theme::RADIUS_PILL);
    if checked {
        base.bg(p.accent).child(icon(Icon::CheckBold, px(15.0), p.on_accent))
    } else {
        base.border_2().border_color(white).bg(theme::hex_alpha(0x000000, 0.45))
    }
}

/// La marque d'une ligne cochable DANS UN MENU. Verre allumé, celle des menus du Mac : rien devant une
/// option non choisie (sa colonne reste), la coche seule devant la choisie, à l'encre principale — une case
/// vide sous un verre clair ne se voyait pas (I-8). Verre coupé : la case. `TENTACLE_MENU_BOX=1` (banc) la
/// rend aussi sous verre.
pub fn menu_check(checked: bool) -> AnyElement {
    if !crate::glass::enabled() || std::env::var("TENTACLE_MENU_BOX").is_ok_and(|v| v == "1") {
        return check(checked).into_any_element();
    }
    mark(20.0)
        .children(checked.then(|| icon(Icon::CheckBold, px(15.0), theme::palette().text_primary)))
        .into_any_element()
}

type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Une ligne à cocher : la case, le libellé (15), une phrase dessous, un détail discret au bout.
#[derive(IntoElement)]
pub struct CheckRow {
    id: ElementId,
    label: SharedString,
    hint: Option<SharedString>,
    detail: Option<SharedString>,
    checked: bool,
    round: bool,
    disabled: bool,
    on_click: Option<Click>,
}

impl CheckRow {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, checked: bool) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            hint: None,
            detail: None,
            checked,
            round: false,
            disabled: false,
            on_click: None,
        }
    }

    /// Ce que le choix entraîne, sous le libellé.
    pub fn hint(mut self, hint: impl Into<SharedString>) -> Self {
        self.hint = Some(hint.into());
        self
    }

    /// Un détail discret, au bout de la ligne.
    pub fn detail(mut self, detail: Option<impl Into<SharedString>>) -> Self {
        self.detail = detail.map(Into::into);
        self
    }

    /// Un choix unique : le rond au lieu de la case.
    pub fn round(mut self) -> Self {
        self.round = true;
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

impl RenderOnce for CheckRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let p = theme::palette();
        let probe = crate::bench::probe(self.id.to_string());
        let focus = (!self.disabled).then(|| crate::focus::handle(self.id.clone(), window, cx));
        let ring = focus
            .as_ref()
            .is_some_and(|focus| crate::focus::shows_ring(focus, window));
        let mark = if self.round {
            radio(self.checked)
        } else {
            check(self.checked)
        };
        div()
            .id(self.id)
            .relative()
            .children(probe)
            .w_full()
            .min_h(px(40.0))
            .px(px(10.0))
            .py(px(8.0))
            .flex()
            .items_center()
            .gap(px(12.0))
            .rounded(theme::RADIUS_MD)
            .text_size(px(15.0))
            .line_height(px(22.0))
            .text_color(p.text_primary)
            // La case s'aligne sur la première ligne quand une phrase suit.
            .when(self.hint.is_some(), |row| row.items_start())
            .child(mark.when(self.hint.is_some(), |mark| mark.mt(px(1.0))))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .child(div().font_weight(theme::WEIGHT_MEDIUM).child(self.label))
                    .children(self.hint.map(|hint| {
                        div()
                            .text_size(px(14.0))
                            .line_height(px(20.0))
                            .text_color(p.text_tertiary)
                            .child(hint)
                    })),
            )
            .children(self.detail.map(|detail| {
                div()
                    .flex_none()
                    .text_size(px(13.0))
                    .text_color(p.text_tertiary)
                    .child(detail)
            }))
            .when_some(focus, |row, focus| row.track_focus(&focus))
            .when(ring, |row| row.child(crate::focus::ring(theme::RADIUS_MD, 2.0)))
            .when(self.disabled, |row| row.opacity(0.5))
            .when(!self.disabled, |row| {
                row.cursor_pointer().hover(move |style| style.bg(p.fill_subtle))
            })
            .when_some(self.on_click.filter(|_| !self.disabled), |row, click| {
                row.on_click(click)
            })
    }
}
