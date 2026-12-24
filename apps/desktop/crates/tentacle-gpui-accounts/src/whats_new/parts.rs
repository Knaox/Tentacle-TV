//! Les morceaux de l'écran des nouveautés : la pastille de sorte (`KindBadge.tsx`), l'en-tête
//! (`ModalHeader`) et le pied (`WhatsNewFooter.tsx` : Précédent, points ou jauge, Suivant / Terminé).
use gpui::{Context, ParentElement, SharedString, Styled, div, prelude::*, px, relative};
use tentacle_client::WhatsNewKind;
use tentacle_gpui_kit::components::{
    Button, ButtonSize, ButtonVariant, IconButton, TitleSize, Tone, modal, tag, title,
};
use tentacle_gpui_kit::{Icon, t, theme};

use super::view::{WhatsNewView, tr};

/// Au-delà, la jauge remplace les points (`MAX_PROGRESS_DOTS`).
const MAX_DOTS: usize = 12;

pub(super) fn kind_badge(kind: WhatsNewKind) -> gpui::Div {
    let (label, tone) = match kind {
        WhatsNewKind::New => ("kindNew", Tone::Key),
        WhatsNewKind::Improved => ("kindImproved", Tone::Neutral),
        WhatsNewKind::Fixed => ("kindFixed", Tone::Neutral),
    };
    tag(tr(label), tone)
}

pub(super) fn kind_dot(kind: WhatsNewKind) -> gpui::Div {
    let p = theme::palette();
    let color = match kind {
        WhatsNewKind::New => p.accent,
        WhatsNewKind::Improved => p.text_secondary,
        WhatsNewKind::Fixed => p.text_tertiary,
    };
    div()
        .mt(px(6.0))
        .size(px(8.0))
        .flex_none()
        .rounded(theme::RADIUS_PILL)
        .bg(color)
}

impl WhatsNewView {
    pub(super) fn header(&self) -> gpui::Div {
        let p = theme::palette();
        let subtitle = match (&self.selection.from, self.selection.to) {
            (Some(from), _) if self.selection.spans_releases => Some(t!("whatsNew:subtitleSince", version = from)),
            (_, Some(to)) => Some(t!("whatsNew:subtitleVersion", version = to)),
            _ => None,
        };
        // Une seule version : son titre à l'affiche.
        let headline = match self.selection.to {
            Some(to) if !self.selection.spans_releases => super::releases::poster(to).0,
            _ => t!("mueSettings:news.title"),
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
                    .child(
                        title(headline, TitleSize::D2)
                            .max_width(px(820.0))
                            .color(p.text_primary),
                    )
                    .children(subtitle.map(|line| {
                        div()
                            .mt(px(4.0))
                            .text_size(px(14.0))
                            .text_color(p.text_tertiary)
                            .child(line)
                    })),
            )
            .child(
                IconButton::new("whatsNew.close", Icon::X)
                    .size(ButtonSize::Small)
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
