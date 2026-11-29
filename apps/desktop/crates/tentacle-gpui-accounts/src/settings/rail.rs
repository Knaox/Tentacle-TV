//! Le RAIL des réglages (`SettingsShell`, `.lgc-sidebar`) : la recherche en tête (240 × 40), puis
//! les rubriques rangées par intention (« Regarder », « Interface », « Vous »). Mesures relevées :
//! titre de groupe 11 / 600 en capitales (0,05 em), ligne de 36 (rayon 12, 12 de marge, icône de
//! 17 dans 18), 2 entre deux lignes, 24 entre deux groupes.
use gpui::{App, ClickEvent, ParentElement, SharedString, Styled, Window, div, prelude::*, px};
use tentacle_gpui_kit::theme::{self, TextScale};
use tentacle_gpui_kit::{Icon, bench, icon};

use crate::text::tracked;

/// Une rubrique du rail.
pub struct RailSection {
    pub id: String,
    pub label: SharedString,
    /// Le titre de son groupe (`settingsWeb:rail.*`).
    pub group: SharedString,
}

/// L'icône d'une rubrique (`ICONS` de `SettingsLayout.tsx`) ; la rubrique ouverte porte la sienne
/// en PLEIN (relevé : « Lecture » active, triangle plein à la teinte franche).
pub fn section_icon(id: &str, active: bool) -> Icon {
    match (id, active) {
        // Le transport est TOUJOURS plein (`components/icons/transport.tsx` de CEF).
        ("playback", _) => Icon::PlayFill,
        ("languages", false) => Icon::Translate,
        ("languages", true) => Icon::TranslateFill,
        ("downloads", false) => Icon::DownloadSimple,
        ("downloads", true) => Icon::DownloadSimpleFill,
        ("appearance", false) => Icon::Palette,
        ("appearance", true) => Icon::PaletteFill,
        ("personalization", false) => Icon::Sparkle,
        ("personalization", true) => Icon::SparkleFill,
        ("family", false) => Icon::Users,
        ("family", true) => Icon::UsersFill,
        (_, false) => Icon::ShieldCheck,
        (_, true) => Icon::ShieldCheckFill,
    }
}

const GROUP_LABEL: TextScale = TextScale {
    size: px(11.0),
    line_height: px(16.5),
    weight: Some(theme::WEIGHT_SEMIBOLD),
    display: false,
    tracking_em: 0.05,
};

type Select = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

/// Les rubriques, sous la recherche ; `on_select(id)` rend le geste d'une ligne.
pub fn rail(
    sections: &[RailSection],
    active: Option<&str>,
    on_select: impl Fn(String) -> Select,
    window: &mut Window,
) -> gpui::Div {
    let p = theme::palette();
    let ink = tentacle_gpui_kit::components::glass_rail::RailInk::current();
    let mut column = div().flex().flex_col();
    let mut last_group: Option<SharedString> = None;
    let mut list = div().flex().flex_col().gap(px(2.0));
    let mut first = true;
    for section in sections {
        if last_group.as_ref() != Some(&section.group) {
            if last_group.is_some() {
                column = column.child(std::mem::replace(&mut list, div().flex().flex_col().gap(px(2.0))));
            }
            column = column.child(
                div()
                    .when(!first, |label| label.mt(px(24.0)))
                    .mb(px(8.0))
                    .px(px(12.0))
                    .child(tracked(
                        section.group.to_uppercase().into(),
                        GROUP_LABEL,
                        px(0.55),
                        ink.label,
                        window,
                    )),
            );
            last_group = Some(section.group.clone());
            first = false;
        }
        let on = active == Some(section.id.as_str());
        let row = div()
            .id(SharedString::from(format!("settings-rail-{}", section.id)))
            .relative()
            .children(bench::probe(format!("settings.rail.{}", section.id)))
            .h(px(36.0))
            .px(px(12.0))
            .flex()
            .items_center()
            .gap(px(10.0))
            .rounded(ink.radius)
            .text_size(px(14.0))
            .line_height(px(20.0))
            .cursor_pointer()
            .map(|row| {
                if on {
                    let row = row.font_weight(theme::WEIGHT_SEMIBOLD).text_color(ink.text_active);
                    match ink.selected.clone() {
                        // Verre : le remplissage rose → violet et son reflet (`.lgc-sidebar-selection`).
                        Some((fill, sheen)) => row.bg(fill).shadow(sheen),
                        None => row.bg(p.fill_soft),
                    }
                } else {
                    let (hover, hover_text) = (ink.hover, ink.text_active);
                    row.font_weight(theme::WEIGHT_MEDIUM)
                        .text_color(ink.text)
                        .hover(move |style| style.bg(hover).text_color(hover_text))
                }
            })
            .child(div().w(px(18.0)).flex_none().flex().justify_center().child(icon(
                section_icon(&section.id, on),
                px(17.0),
                if on { p.accent } else { p.text_tertiary },
            )))
            .child(div().min_w_0().truncate().child(section.label.clone()))
            .on_click(on_select(section.id.clone()));
        list = list.child(row);
    }
    column.child(list)
}
