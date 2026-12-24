//! LES PUCES de la palette : un genre, un studio (et son nombre), une recherche récente (sa croix la retire).
//! Celle que le clavier ou la souris vise s'inverse, comme une puce choisie.
use gpui::{AnyElement, Context, Div, Stateful, div, prelude::*, px};
use tentacle_client::{OmniboxLine, OmniboxSection};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, i18n, icon};

use super::Palette;
use super::rows::said;

impl Palette {
    pub(super) fn chip(
        &self,
        shell: Stateful<Div>,
        (index, section, line): (usize, OmniboxSection, &OmniboxLine),
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let p = theme::palette();
        let active = self.active == index as i64;
        let (ground, ink, quiet) = if active {
            (p.cta_primary_bg, p.cta_primary_fg, p.cta_primary_fg)
        } else {
            (p.fill_subtle, p.text_secondary, p.text_tertiary)
        };
        let recent = section == OmniboxSection::Recent;
        // Un genre ou un studio trouvé dit ce qu'il est ; la liste des genres n'a pas à le répéter.
        let kind = (section == OmniboxSection::Facets)
            .then(|| line.meta.first().map(said))
            .flatten();
        let remove = recent.then(|| {
            let query = line.title.clone();
            div()
                .id(("palette.removeRecent", index))
                .mr(px(-8.0))
                .size(px(24.0))
                .flex()
                .flex_none()
                .items_center()
                .justify_center()
                .rounded(theme::RADIUS_PILL)
                .hover(move |style| style.bg(p.fill_medium))
                .tooltip(tentacle_gpui_kit::cards::tip::text(i18n::tr("search:removeRecent")))
                .on_click(cx.listener(move |palette, _: &gpui::ClickEvent, _, cx| {
                    cx.stop_propagation();
                    palette.forget(Some(query.clone()), cx);
                }))
                .child(icon(Icon::XBold, px(11.0), quiet))
        });
        shell
            .flex()
            .flex_none()
            .max_w_full()
            .items_center()
            .gap(px(7.0))
            .h(px(36.0))
            .px(px(15.0))
            .rounded(theme::RADIUS_PILL)
            .bg(ground)
            .text_size(px(13.5))
            .line_height(px(18.0))
            .font_weight(WEIGHT_SEMIBOLD)
            .text_color(ink)
            .whitespace_nowrap()
            .children(recent.then(|| icon(Icon::Clock, px(15.0), quiet)))
            .child(div().min_w_0().truncate().child(line.title.clone()))
            .children(kind.map(|kind| div().font_weight(WEIGHT_MEDIUM).text_color(quiet).child(kind)))
            .children(line.count.map(|count| {
                div()
                    .font_weight(WEIGHT_MEDIUM)
                    .text_color(quiet)
                    .child((count as i64).to_string())
            }))
            .children(remove)
            .into_any_element()
    }
}
