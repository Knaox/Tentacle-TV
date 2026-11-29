//! « Licences » (`LicensesSection.tsx`) : la mention de l'AGPL (copyright, absence de garantie), la
//! source de CETTE version (le tag `desktop-v<version>`), puis les composants tiers de CE système —
//! nom, version en quaternaire, licence à droite, mention, adresse de la source.
//!
//! La liste est un fichier de DONNÉES (`licenses.tsv`), écrit par `apps/desktop/tools/licenses.py`
//! d'après `cargo metadata` : les crates que le binaire embarque sur chaque cible.
//! Écart : pas de « Textes des licences » (les textes complets lisibles hors ligne).
use std::sync::OnceLock;

use gpui::{Div, ParentElement, Styled, Window, div, prelude::*, px};
use tentacle_gpui_kit::{t, theme};

use super::APP_VERSION;
use crate::text::tracked_line;

const DATA: &str = include_str!("licenses.tsv");
const SOURCE_URL: &str = "https://github.com/Knaox/Tentacle-TV";

/// La lettre de CE système dans la colonne des cibles.
const HERE: char = if cfg!(target_os = "windows") {
    'w'
} else if cfg!(target_os = "macos") {
    'm'
} else {
    'l'
};

#[derive(Debug, PartialEq)]
struct Component {
    name: &'static str,
    version: &'static str,
    license: &'static str,
    targets: &'static str,
    source: &'static str,
    note: &'static str,
}

fn parse(data: &'static str) -> Vec<Component> {
    data.lines()
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .filter_map(|line| {
            let mut fields = line.split('\t');
            Some(Component {
                name: fields.next()?,
                version: fields.next()?,
                license: fields.next()?,
                targets: fields.next()?,
                source: fields.next()?,
                note: fields.next().unwrap_or(""),
            })
        })
        .collect()
}

/// Les composants embarqués sur CE système.
fn here() -> &'static [Component] {
    static LIST: OnceLock<Vec<Component>> = OnceLock::new();
    LIST.get_or_init(|| {
        parse(DATA)
            .into_iter()
            .filter(|component| component.targets.contains(HERE))
            .collect()
    })
}

fn small(text: &'static str, color: gpui::Rgba) -> Div {
    div()
        .text_size(px(12.0))
        .line_height(px(16.0))
        .text_color(color)
        .child(text)
}

fn row(index: usize, component: &'static Component) -> Div {
    let p = theme::palette();
    let mut row = div()
        .py(px(8.0))
        .when(index > 0, |row| row.border_t_1().border_color(p.border_subtle))
        .child(
            div()
                .flex()
                .items_baseline()
                .justify_between()
                .gap(px(16.0))
                .child(
                    div()
                        .flex()
                        .gap(px(4.0))
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .font_weight(theme::WEIGHT_MEDIUM)
                        .child(div().text_color(p.text_secondary).child(component.name))
                        .child(div().text_color(p.text_quaternary).child(component.version)),
                )
                .child(div().flex_none().child(small(component.license, p.text_tertiary))),
        );
    if !component.note.is_empty() {
        row = row.child(small(component.note, p.text_quaternary));
    }
    row.child(small(component.source, p.text_tertiary))
}

/// La section, posée sous « Licence » de la page des crédits.
pub fn section(window: &mut Window) -> Div {
    let p = theme::palette();
    let source = format!("{SOURCE_URL}/tree/desktop-v{APP_VERSION}");
    let target = source.clone();
    let paragraph = |text: String| {
        div()
            .text_size(px(14.0))
            .line_height(px(22.75))
            .text_color(p.text_tertiary)
            .child(text)
    };
    div()
        .child(div().mt(px(40.0)).child(tracked_line(
            t!("about:licensesTitle"),
            theme::HEADING_2,
            p.text_primary,
            window,
        )))
        .child(paragraph(t!("about:tentacleLicense", version = APP_VERSION)).mt(px(12.0)))
        .child(paragraph(t!("about:sourceCode")).mt(px(8.0)))
        .child(
            div()
                .id("licenses-source")
                .text_size(px(14.0))
                .text_color(p.accent)
                .cursor_pointer()
                .hover(|style| style.underline())
                .child(source)
                .on_click(move |_, _, cx| cx.open_url(&target)),
        )
        .child(div().mt(px(32.0)).child(tracked_line(
            t!("about:thirdPartyTitle"),
            theme::HEADING_3,
            p.text_primary,
            window,
        )))
        .child(
            div()
                .mt(px(12.0))
                .children(here().iter().enumerate().map(|(index, c)| row(index, c))),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_fichier_se_lit_entier() {
        let all = parse(DATA);
        let lines = DATA.lines().filter(|line| !line.starts_with('#')).count();
        assert_eq!(all.len(), lines, "une ligne sans ses colonnes");
        assert!(
            all.iter()
                .all(|c| !c.name.is_empty() && !c.license.is_empty() && !c.source.is_empty())
        );
        assert!(
            all.iter()
                .all(|c| !c.targets.is_empty() && c.targets.chars().all(|l| "wml".contains(l)))
        );
        // GPUI est embarqué partout, et une copie retouchée dit d'où elle vient.
        let gpui = all.iter().find(|c| c.name == "gpui-pre").expect("gpui-pre");
        assert_eq!(gpui.targets, "wml");
        assert!(all.iter().any(|c| c.note.contains("apps/desktop/vendor/")));
    }

    #[test]
    fn la_liste_de_ce_systeme_seulement() {
        assert!(!here().is_empty());
        assert!(here().iter().all(|c| c.targets.contains(HERE)));
    }
}
