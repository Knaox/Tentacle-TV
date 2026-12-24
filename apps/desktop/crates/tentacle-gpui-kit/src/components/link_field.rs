//! UN LIEN À COPIER : l'adresse sur le voile d'un champ, son bouton au bout, dans la boîte. Une seule pour
//! les listes, les statistiques, les playlists et les invitations.
//!
//! ```ignore
//! link_field("list-share", url, self.copied, cx.listener(move |view, _, _, cx| view.copy(cx)))
//! ```
use gpui::{App, ClickEvent, IntoElement, SharedString, Window, div, prelude::*, px};

use super::{Button, ButtonSize, ButtonVariant};
use crate::theme;
use crate::{Icon, i18n};

/// `id` nomme aussi le bouton (`<id>-copy`). `copied` : « Copié », la coche.
pub fn link_field(
    id: &str,
    url: impl Into<SharedString>,
    copied: bool,
    on_copy: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let p = theme::palette();
    let label = i18n::tr(if copied { "common:linkCopied" } else { "common:copyLink" });
    div()
        .w_full()
        .h(px(50.0))
        .pl(px(16.0))
        .pr(px(7.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .rounded(super::field::RADIUS)
        .bg(p.fill_medium)
        .child(
            div()
                .min_w_0()
                .flex_1()
                .truncate()
                .text_size(px(15.0))
                .text_color(p.text_secondary)
                .child(url.into()),
        )
        .child(
            Button::new(SharedString::from(format!("{id}-copy")), label)
                .variant(if copied {
                    ButtonVariant::Accent
                } else {
                    ButtonVariant::Solid
                })
                .size(ButtonSize::Small)
                .icon(if copied { Icon::Check } else { Icon::Copy })
                .on_click(on_copy),
        )
}
