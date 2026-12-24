//! Les ÉTAPES (`steps`) : la carte de la référence (un service à relier, dans l'administration d'une extension) —
//! un panneau cerclé, une rangée par étape séparée d'un filet : le numéro dans un rond, le titre, l'état en
//! pastille À DROITE (« ✓ Prêt », « ⓘ À faire », « Erreur »), un chevron. L'étape COURANTE (ou en erreur) est
//! dépliée — sa phrase et ses enfants sous le titre —, les autres repliées ; un clic sur la rangée les ouvre.
use gpui::{Context, Div, Window, div, prelude::*, px};
use tentacle_client::{ViewBadge, ViewStep, ViewStepState, ViewTone};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, icon, t};

use crate::look;
use crate::pane::Pane;
use crate::parts::paragraphs;

/// L'état d'une étape en pastille (son mot, son ton, son icône).
fn state_badge(state: ViewStepState) -> ViewBadge {
    let (label, tone, glyph) = match state {
        ViewStepState::Done => (t!("extensionViews:stepDone"), ViewTone::Success, "check"),
        ViewStepState::Error => (t!("extensionViews:stepError"), ViewTone::Danger, "alert"),
        ViewStepState::Current | ViewStepState::Todo => (t!("extensionViews:stepTodo"), ViewTone::Warning, "info"),
    };
    ViewBadge {
        label,
        tone,
        icon: Some(glyph.to_owned()),
    }
}

impl Pane {
    pub(super) fn steps_node(
        &mut self,
        key: &str,
        items: &[ViewStep],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let mut card = div()
            .w_full()
            .rounded(theme::RADIUS_2XL)
            .bg(p.surface_1)
            .border_1()
            .border_color(p.border_subtle)
            .flex()
            .flex_col();
        for (index, step) in items.iter().enumerate() {
            let scope = format!("{key}.s{index}");
            // Ouverte d'office : l'étape à faire maintenant (ou en erreur) ; l'utilisateur garde la main ensuite.
            let open_by_default = matches!(step.state, ViewStepState::Current | ViewStepState::Error);
            let folded = self.ui.is_collapsed(&scope, !open_by_default);
            let number = div()
                .flex_none()
                .size(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .bg(p.fill_soft)
                .text_size(px(12.0))
                .font_weight(WEIGHT_BOLD)
                .text_color(p.text_secondary)
                .child((index + 1).to_string());
            let toggle = scope.clone();
            let head = div()
                .id(look::id(&scope, "step"))
                .w_full()
                .px(px(16.0))
                .py(px(14.0))
                .flex()
                .items_center()
                .gap(px(12.0))
                .cursor_pointer()
                .child(number)
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .text_size(px(14.0))
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(step.title.clone()),
                )
                .child(look::badge(&state_badge(step.state)))
                .child(icon(
                    if folded { Icon::CaretRight } else { Icon::CaretDown },
                    px(16.0),
                    p.text_tertiary,
                ))
                .on_click(cx.listener(move |pane, _, _, cx| {
                    let now = pane.ui.is_collapsed(&toggle, !open_by_default);
                    pane.ui.collapsed.insert(toggle.clone(), !now);
                    cx.notify();
                }));
            let mut row = div()
                .w_full()
                .flex()
                .flex_col()
                .when(index > 0, |row| row.border_t_1().border_color(p.border_subtle));
            row = row.child(head);
            if !folded {
                // Sous le titre, aligné sur lui (24 du rond + 12 d'écart + 16 de marge).
                let mut body = div()
                    .w_full()
                    .pl(px(52.0))
                    .pr(px(16.0))
                    .pb(px(16.0))
                    .flex()
                    .flex_col()
                    .gap(px(10.0));
                if let Some(text) = &step.text {
                    body = body.child(
                        div()
                            .text_size(px(13.0))
                            .line_height(px(19.0))
                            .text_color(p.text_secondary)
                            .child(paragraphs(text, 4.0, None)),
                    );
                }
                body = body.children(self.nodes(&step.children, &scope, 0, window, cx));
                row = row.child(body);
            }
            card = card.child(row);
        }
        card
    }
}
