//! Les morceaux de l'écran des nouveautés : la pastille de sorte (`KindBadge.tsx`), l'en-tête
//! (`ModalHeader`) et le pied (`WhatsNewFooter.tsx` : Précédent, points ou jauge, Suivant / Terminé).
use gpui::{Context, ParentElement, SharedString, Styled, Window, div, prelude::*, px, relative};
use tentacle_client::WhatsNewKind;
use tentacle_gpui_kit::components::{Button, ButtonVariant, modal};
use tentacle_gpui_kit::{Icon, bench, icon, t, theme};

use super::view::{WhatsNewView, tr};
use crate::text::tracked_title;

/// Au-delà, la jauge remplace les points (`MAX_PROGRESS_DOTS`).
const MAX_DOTS: usize = 12;

pub(super) fn kind_badge(kind: WhatsNewKind) -> gpui::Div {
    let p = theme::palette();
    let (label, bg, ink) = match kind {
        WhatsNewKind::New => ("kindNew", p.accent_soft, p.accent),
        WhatsNewKind::Improved => ("kindImproved", p.fill_soft, p.text_primary),
        WhatsNewKind::Fixed => ("kindFixed", p.fill_soft, p.text_secondary),
    };
    div()
        .h(px(22.0))
        .px(px(8.0))
        .flex()
        .items_center()
        .rounded(theme::RADIUS_SM)
        .bg(bg)
        .text_color(ink)
        .text_size(px(11.0))
        .font_weight(theme::WEIGHT_SEMIBOLD)
        .child(tr(label).to_uppercase())
}

pub(super) fn kind_dot(kind: WhatsNewKind) -> gpui::Div {
    let p = theme::palette();
    let color = match kind {
        WhatsNewKind::New => p.accent,
        WhatsNewKind::Improved => p.text_secondary,
        WhatsNewKind::Fixed => p.text_quaternary,
    };
    div()
        .mt(px(6.0))
        .size(px(8.0))
        .flex_none()
        .rounded(theme::RADIUS_PILL)
        .bg(color)
}

impl WhatsNewView {
    pub(super) fn header(&self, window: &mut Window) -> gpui::Div {
        let p = theme::palette();
        let subtitle = match (&self.selection.from, self.selection.to) {
            (Some(from), _) if self.selection.spans_releases => Some(t!("whatsNew:subtitleSince", version = from)),
            (_, Some(to)) => Some(t!("whatsNew:subtitleVersion", version = to)),
            _ => None,
        };
        div()
            .px(px(24.0))
            .pt(px(20.0))
            .pb(px(16.0))
            .flex()
            .items_start()
            .justify_between()
            .gap(px(16.0))
            .border_b_1()
            .border_color(p.border_subtle)
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .child(tracked_title(
                        tr("title"),
                        theme::HEADING_3,
                        p.text_primary,
                        px(700.0),
                        window,
                    ))
                    .children(subtitle.map(|line| {
                        div()
                            .mt(px(4.0))
                            .text_size(px(14.0))
                            .text_color(p.text_tertiary)
                            .child(line)
                    })),
            )
            .child(
                div()
                    .id("whatsNew.close")
                    .relative()
                    .children(bench::probe("whatsNew.close"))
                    .mt(px(-4.0))
                    .mr(px(-8.0))
                    .size(px(36.0))
                    .flex()
                    .flex_none()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_PILL)
                    .cursor_pointer()
                    .hover(|style| style.bg(p.fill_soft))
                    .child(icon(Icon::X, px(20.0), p.text_secondary))
                    .on_click(|_, _, cx| modal::close(cx)),
            )
    }

    pub(super) fn footer(&self, cx: &mut Context<Self>) -> gpui::Div {
        let p = theme::palette();
        let count = self.selection.features.len();
        let last = self.index + 1 >= count;
        let center = if count > MAX_DOTS {
            div()
                .w_full()
                .max_w(px(260.0))
                .h(px(4.0))
                .rounded(theme::RADIUS_PILL)
                .bg(p.fill_strong)
                .child(
                    div()
                        .h_full()
                        .w(relative((self.index + 1) as f32 / count as f32))
                        .rounded(theme::RADIUS_PILL)
                        .bg(p.text_primary),
                )
        } else {
            let mut dots = div().flex().items_center().gap(px(8.0));
            for i in 0..count {
                let current = i == self.index;
                let side = if current { 13.0 } else { 10.0 };
                dots = dots.child(
                    div()
                        .id(SharedString::from(format!("whatsNew.dot.{i}")))
                        .size(px(side))
                        .rounded(theme::RADIUS_PILL)
                        .bg(if current { p.text_primary } else { p.fill_strong })
                        .cursor_pointer()
                        .on_click(cx.listener(move |view, _, _, cx| view.go(i as isize, cx))),
                );
            }
            dots
        };
        let index = self.index as isize;
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(16.0))
            .border_t_1()
            .border_color(p.border_subtle)
            .px(px(24.0))
            .py(px(16.0))
            .child(
                Button::new("whatsNew.previous", tr("previous"))
                    .variant(ButtonVariant::Soft)
                    .disabled(self.index == 0)
                    .on_click(cx.listener(move |view, _, _, cx| view.go(index - 1, cx))),
            )
            .child(div().min_w_0().flex_1().flex().justify_center().child(center))
            .child(
                Button::new("whatsNew.next", if last { tr("done") } else { tr("next") })
                    .variant(ButtonVariant::Solid)
                    .on_click(cx.listener(move |view, _, _, cx| {
                        if last {
                            modal::close(cx);
                        } else {
                            view.go(index + 1, cx);
                        }
                    })),
            )
    }
}
