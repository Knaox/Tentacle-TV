//! « En savoir plus » (`RemoteGuide`) : replié par défaut, rien n'y est exigé. Ouvert : l'intro, les
//! modes (`modes`), les ports de la box (`ports`), le plan B (replié lui aussi) et la sécurité.
//! ⚠️ Pas encore : le mandataire et ses exemples, la vérification depuis Internet, le guide écrit
//! (`rapport.md`).
use gpui::{
    Context, Div, FontWeight, InteractiveElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_gpui_kit::components;
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, icon, t};

use super::RemotePage;

/// Un paragraphe secondaire (14, `leading-relaxed`).
fn prose(text: String) -> Div {
    div()
        .text_size(px(14.0))
        .line_height(px(20.0))
        .text_color(theme::palette().text_secondary)
        .child(text)
}

impl RemotePage {
    pub(super) fn more(&self, cx: &mut Context<Self>) -> Div {
        let p = theme::palette();
        let open = self.more_open;
        // `ui-panel min-h-14 px-5 py-3 text-[15px] font-semibold`, le survol sur `--surface-2`.
        let toggle = components::panel().child(
            div()
                .id("remote-more")
                .min_h(px(56.0))
                .px(crate::pan::SIDE)
                .py(px(12.0))
                .flex()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .rounded(px(18.0))
                .cursor_pointer()
                .hover(|style| style.bg(theme::palette().surface_2))
                .text_size(px(15.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary)
                .child(t!("remoteAccess:moreLabel"))
                .child(icon(
                    if open { Icon::CaretUp } else { Icon::CaretDown },
                    px(18.0),
                    p.text_tertiary,
                ))
                .on_click(cx.listener(|page, _, _, cx| {
                    page.more_open = !page.more_open;
                    cx.notify();
                })),
        );
        let plan_b_open = self.plan_b_open;
        let plan_b = components::panel()
            .child(
                div()
                    .id("remote-plan-b")
                    .min_h(px(44.0))
                    .px(crate::pan::SIDE)
                    .py(px(16.0))
                    .flex()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .cursor_pointer()
                    .text_size(px(16.0))
                    .line_height(px(22.0))
                    .font_weight(theme::WEIGHT_650)
                    .text_color(p.text_primary)
                    .child(t!("remoteAccess:planBTitle"))
                    .child(icon(
                        if plan_b_open { Icon::CaretUp } else { Icon::CaretDown },
                        px(18.0),
                        p.text_tertiary,
                    ))
                    .on_click(cx.listener(|page, _, _, cx| {
                        page.plan_b_open = !page.plan_b_open;
                        cx.notify();
                    })),
            )
            .when(plan_b_open, |panel| {
                panel.child(
                    div()
                        .px(crate::pan::SIDE)
                        .pb(px(20.0))
                        .child(prose(t!("remoteAccess:planBBody"))),
                )
            });
        let mut notes = div().mt(px(8.0)).pl(px(20.0)).flex().flex_col().gap(px(4.0));
        for key in ["security_default", "security_secrets", "security_https"] {
            notes = notes.child(prose(format!("• {}", t!(&format!("remoteAccess:{key}")))));
        }
        let security = crate::pan::pan().child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .text_size(px(16.0))
                .line_height(px(22.0))
                .font_weight(theme::WEIGHT_650)
                .text_color(p.text_primary)
                .child(icon(Icon::ShieldCheck, px(16.0), p.text_tertiary))
                .child(t!("remoteAccess:securityTitle")),
        );
        div().child(toggle).when(open, |section| {
            section.child(
                div()
                    .mt(crate::pan::BETWEEN)
                    .flex()
                    .flex_col()
                    .gap(crate::pan::BETWEEN)
                    .child(
                        div()
                            .text_size(px(14.0))
                            .line_height(px(20.0))
                            .text_color(p.text_tertiary)
                            .child(t!("remoteAccess:moreIntro")),
                    )
                    .children(self.data.get().map(|data| super::modes::modes(&data.state)))
                    .children(self.data.get().map(|data| super::ports::ports(&data.state)))
                    .child(plan_b)
                    .child(security.child(notes)),
            )
        })
    }
}
