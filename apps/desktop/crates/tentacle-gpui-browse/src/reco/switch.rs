//! « Pour vous · Affiner » — `RecoSectionSwitch.tsx` : les deux sections de la page
//! Recommandations, un segment en tête (`lg-seg`). Des LIENS : chaque section a son adresse, et le
//! passage de l'une à l'autre REMPLACE l'adresse (un aller-retour n'empile pas l'historique).
//!
//! Le repère de la section choisie : une pastille NEUTRE (`--surface-4`, `--shadow-edge`).
//! Écart : sous le web il GLISSE d'une section à l'autre (`SlidingMarker`) ; ici chaque section
//! est une page neuve, le repère paraît donc posé.
use gpui::{Div, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{bench, i18n, route};

/// Les deux sections, et leurs adresses (`lib/recoSections.ts`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RecoSection {
    ForYou,
    Refine,
}

pub const RECO_PATH: &str = "/recommendations";
pub const RECO_REFINE_PATH: &str = "/recommendations/refine";

const SECTIONS: [(RecoSection, &str, &str, Icon); 2] = [
    (RecoSection::ForYou, RECO_PATH, "swipe:sectionForYou", Icon::Sparkle),
    (
        RecoSection::Refine,
        RECO_REFINE_PATH,
        "swipe:sectionRefine",
        Icon::Slideshow,
    ),
];

/// Le segment, posé dans sa rangée (`row-gutter pt-5`).
pub fn section_switch(current: RecoSection) -> Div {
    let p = theme::palette();
    let links = SECTIONS.iter().map(|&(section, path, label, glyph)| {
        let selected = section == current;
        let name = SharedString::from(format!("reco.section.{path}"));
        let ink = if selected { p.text_primary } else { p.text_secondary };
        let link = div()
            .id(name.clone())
            .children(bench::probe(name))
            .relative()
            .flex()
            .items_center()
            .gap(px(6.0))
            .min_h(px(36.0))
            .px(px(16.0))
            .rounded(theme::RADIUS_PILL)
            .text_size(px(14.0))
            .line_height(px(20.0))
            .font_weight(WEIGHT_SEMIBOLD)
            .text_color(ink)
            .cursor_pointer()
            .child(icon(glyph, px(15.0), ink))
            .child(i18n::tr(label));
        if selected {
            link.bg(p.surface_4)
                .shadow(theme::box_shadow(theme::shadows().shadow_edge))
        } else {
            // `hover:text-content-primary` (transition des couleurs, 150 ms).
            link.hover(|style| style.text_color(p.text_primary))
                .on_click(move |_, _, cx| route::replace(path, cx))
        }
    });
    // `ring-1 ring-line-strong` : un anneau HORS de la boîte (il ne prend aucune place).
    let ring = gpui::BoxShadow {
        color: p.border_strong.into(),
        offset: gpui::point(px(0.0), px(0.0)),
        blur_radius: px(0.0),
        spread_radius: px(1.0),
        inset: false,
    };
    div().flex().px(theme::ROW_GUTTER_DESKTOP).pt(px(20.0)).child(
        div()
            .flex()
            .flex_none()
            .items_center()
            .p(px(3.0))
            .rounded(theme::RADIUS_PILL)
            .bg(p.surface_2)
            .shadow(vec![ring])
            .children(links),
    )
}
