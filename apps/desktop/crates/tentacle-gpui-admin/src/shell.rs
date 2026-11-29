//! La coquille maître-détail de l'administration (`AdminLayout.tsx`, `SettingsShell fluid`) : le
//! rail des sections à gauche (240, collé sous la barre), rangées en groupes, la page à droite,
//! pleine largeur. Les sections viennent du moteur (`admin.sections` : ce que le serveur déclare, sa
//! Famille). Passer d'une section à l'autre REMPLACE l'adresse : Retour ramène d'où l'on est venu.
//!
//! ⚠️ Le rail est le `SettingsShell` des réglages : à remplacer par celui du kit dès qu'il y sera
//! (`besoins/socle.md`, 16/11).
use gpui::{
    App, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, Window,
    div, prelude::FluentBuilder, px,
};
use tentacle_client::AdminSection;
use tentacle_gpui_kit::components::glass_rail::{self, RailInk};
use tentacle_gpui_kit::components::tracked::tracked;
use tentacle_gpui_kit::theme::TextScale;
use tentacle_gpui_kit::{Icon, i18n, icon, route, theme};

/// Le chemin d'une section : la vue d'ensemble est l'index `/admin`.
pub fn section_path(id: &str) -> String {
    if id == "overview" {
        "/admin".to_owned()
    } else {
        format!("/admin/{id}")
    }
}

/// L'icône d'une section (`adminSections.tsx`, Phosphor en 17).
fn section_icon(id: &str) -> Option<Icon> {
    Some(match id {
        "overview" => Icon::SquaresFour,
        "sessions" => Icon::MonitorPlay,
        "tickets" => Icon::Lifebuoy,
        "users" => Icon::Users,
        "family" => Icon::HandHeart,
        "downloads" => Icon::DownloadSimple,
        "services" => Icon::HardDrives,
        "metadata" => Icon::Database,
        "remote-access" => Icon::Globe,
        "plugins" => Icon::PuzzlePiece,
        "system" => Icon::SlidersHorizontal,
        _ => return None,
    })
}

/// Le titre d'un groupe : 11 / 16,5, demi-gras.
const GROUP_LABEL: TextScale = TextScale {
    size: px(11.0),
    line_height: px(16.5),
    weight: Some(FontWeight::SEMIBOLD),
    display: false,
    tracking_em: 0.05,
};

/// Le rail : les groupes dans l'ordre d'arrivée (la vue d'ensemble, hors groupe, d'abord).
pub fn rail(sections: &[AdminSection], active: &str, window: &mut Window) -> Div {
    let ink = RailInk::current();
    let mut groups: Vec<(Option<&'static str>, Vec<&AdminSection>)> = Vec::new();
    for section in sections {
        match groups.iter_mut().find(|(group, _)| *group == section.group) {
            Some((_, members)) => members.push(section),
            None => groups.push((section.group, vec![section])),
        }
    }
    let mut column = div().w(px(240.0)).flex_none().flex().flex_col();
    for (index, (group, members)) in groups.into_iter().enumerate() {
        let mut block = div().when(index > 0, |block| block.mt(px(24.0)));
        if let Some(group) = group {
            block = block.child(
                // `text-[11px] font-semibold uppercase tracking-wider` : 0,05 em, soit 0,55.
                div().mb(px(8.0)).px(px(12.0)).child(tracked(
                    i18n::tr(&format!("admin:{group}")).to_uppercase().into(),
                    GROUP_LABEL,
                    px(0.55),
                    ink.label,
                    window,
                )),
            );
        }
        let list = members
            .into_iter()
            .fold(div().flex().flex_col().gap(px(2.0)), |list, section| {
                list.child(item(section, section.id == active))
            });
        column = column.child(block.child(list));
    }
    // Verre allumé : la plaque de `useGlassSidebar` derrière le rail.
    glass_rail::plate(column)
}

/// Une ligne (`lgc-sidebar-item`) : 36 de haut, rayon 12, l'icône de 17 dans 18, 14 points ;
/// active : `--fill-soft`, 600, l'icône à l'accent ; sinon 500, encre secondaire, survol `--fill-subtle`.
fn item(section: &AdminSection, active: bool) -> impl IntoElement {
    let p = theme::palette();
    let ink = RailInk::current();
    let path = section_path(section.id);
    let tone = if active { p.accent } else { p.text_tertiary };
    let hover = ink.hover;
    let hover_text = ink.text_active;
    div()
        .id(gpui::ElementId::Name(format!("admin-rail-{}", section.id).into()))
        .h(px(36.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .rounded(ink.radius)
        .text_size(px(14.0))
        .line_height(px(20.0))
        .cursor_pointer()
        .when(active, |row| {
            let row = row.font_weight(FontWeight::SEMIBOLD).text_color(ink.text_active);
            match ink.selected.clone() {
                // Verre : le remplissage rose → violet et son reflet (`.lgc-sidebar-selection`).
                Some((fill, sheen)) => row.bg(fill).shadow(sheen),
                None => row.bg(p.fill_soft),
            }
        })
        .when(!active, |row| {
            row.font_weight(FontWeight::MEDIUM)
                .text_color(ink.text)
                .hover(move |style| style.bg(hover).text_color(hover_text))
        })
        .children(section_icon(section.id).map(|which| {
            div()
                .w(px(18.0))
                .flex_none()
                .flex()
                .justify_center()
                .child(icon(which, px(17.0), tone))
        }))
        .child(div().truncate().child(i18n::tr(&format!("admin:{}", section.label))))
        .on_click(move |_, _, cx: &mut App| route::replace(path.as_str(), cx))
}
