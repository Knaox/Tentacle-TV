//! Les RÉSULTATS d'une recherche : les réglages trouvés, réglables sur place, chacun disant où il vit.
//! Le moteur cherche dans son catalogue (`settingsHereSearch`), `extras.rs` dans les lignes d'ici.
use gpui::{Context, IntoElement, ParentElement, SharedString, Styled, Window, div, px};
use tentacle_gpui_kit::{i18n, t};

use super::group::{SettingRow, framed, group};
use super::line::{line_hint, line_title};
use super::page::{SettingsPage, text_of};
use super::placement::{Section, find};

/// Les deux listes en une, les mieux trouvés d'abord ; à poids égal, l'ordre où on les a rendus. PUR.
fn merged(mut hits: Vec<(String, u32)>, more: Vec<(String, u32)>) -> Vec<String> {
    hits.extend(more);
    hits.sort_by_key(|(_, score)| std::cmp::Reverse(*score));
    let mut ids: Vec<String> = Vec::new();
    for (id, _) in hits {
        if !ids.contains(&id) {
            ids.push(id);
        }
    }
    ids
}

impl SettingsPage {
    pub(super) fn results(
        &self,
        sections: &[Section],
        query: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let engine = self.hits.get().cloned().unwrap_or_default();
        let engine = engine.into_iter().map(|hit| (hit.entry_id, hit.score)).collect();
        let ids = merged(engine, super::extras::search(query, sections));
        let mut rows: Vec<SettingRow> = Vec::new();
        for id in &ids {
            let Some((section, panel, entry)) = find(sections, id) else {
                continue;
            };
            let place = t!(
                "settingsWeb:search.where",
                section = i18n::tr(&format!("settingsWeb:sections.{}.label", section.id)),
                group = text_of(&panel.title.ns, &panel.title.key)
            );
            if let Some(mut row) = self.row(entry, None, true, window, cx) {
                row.place = Some(place.into());
                rows.push(row);
            }
        }
        if rows.is_empty() {
            // Le moteur cherche encore : rien à annoncer.
            if self.hits.is_loading() {
                return div();
            }
            return div().child(
                framed("search-empty")
                    .child(line_title(t!("settingsWeb:search.empty", query = query)))
                    .child(line_hint(t!("settingsWeb:search.emptyHint")).mt(px(4.0))),
            );
        }
        let count = line_hint(t!("settingsWeb:search.count", count = rows.len())).mb(px(12.0));
        div()
            .child(count)
            .child(group("search", SharedString::default(), None, None, rows, None).into_any_element())
    }
}

#[cfg(test)]
mod tests {
    use super::merged;

    #[test]
    fn the_best_found_comes_first_and_only_once() {
        let of = |pairs: &[(&str, u32)]| pairs.iter().map(|(id, score)| ((*id).to_owned(), *score)).collect();
        let ids = merged(
            of(&[("theme", 8), ("glass", 2)]),
            of(&[("colorTheme", 12), ("theme", 1)]),
        );
        assert_eq!(ids, ["colorTheme", "theme", "glass"]);
    }
}
