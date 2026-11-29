//! La coquille maître-détail de l'administration (`AdminLayout.tsx`, `SettingsShell fluid`) : le
//! rail des sections à gauche (240, collé sous la barre), rangées en groupes, la page à droite,
//! pleine largeur. Les sections viennent du moteur (`admin.sections` : ce que le serveur déclare, sa
//! Famille). Passer d'une section à l'autre REMPLACE l'adresse : Retour ramène d'où l'on est venu.
//!
//! ⚠️ Le rail est le `SettingsShell` des réglages : à remplacer par celui du kit dès qu'il y sera
//! (`besoins/socle.md`, 16/11).
use gpui::{
    App, Div, FontWeight, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};
use tentacle_client::AdminSection;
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

/// Le rail : les groupes dans l'ordre d'arrivée (la vue d'ensemble, hors groupe, d'abord).
pub fn rail(sections: &[AdminSection], active: &str) -> Div {
    let p = theme::palette();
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
                div()
                    .mb(px(8.0))
                    .px(px(12.0))
                    .text_size(px(11.0))
                    .line_height(px(16.5))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(p.text_tertiary)
                    .child(i18n::tr(&format!("admin:{group}")).to_uppercase()),
            );
        }
        let list = members
            .into_iter()
            .fold(div().flex().flex_col().gap(px(2.0)), |list, section| {
                list.child(item(section, section.id == active))
            });
        column = column.child(block.child(list));
    }
    column
}

/// Une ligne (`lgc-sidebar-item`) : 36 de haut, rayon 12, l'icône de 17 dans 18, 14 points ;
/// active : `--fill-soft`, 600, l'icône à l'accent ; sinon 500, encre secondaire, survol `--fill-subtle`.
fn item(section: &AdminSection, active: bool) -> impl IntoElement {
    let p = theme::palette();
    let path = section_path(section.id);
    let tone = if active { p.accent } else { p.text_tertiary };
    div()
        .id(gpui::ElementId::Name(format!("admin-rail-{}", section.id).into()))
        .h(px(36.0))
        .px(px(12.0))
        .flex()
        .items_center()
        .gap(px(10.0))
        .rounded(theme::RADIUS_LG)
        .text_size(px(14.0))
        .line_height(px(20.0))
        .cursor_pointer()
        .when(active, |row| {
            row.bg(p.fill_soft)
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(p.text_primary)
        })
        .when(!active, |row| {
            row.font_weight(FontWeight::MEDIUM)
                .text_color(p.text_secondary)
                .hover(|style| {
                    style
                        .bg(theme::palette().fill_subtle)
                        .text_color(theme::palette().text_primary)
                })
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
