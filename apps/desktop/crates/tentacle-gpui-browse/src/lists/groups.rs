//! « REGROUPER » de Mes favoris — `FavoritesGroupPicker`, `FavoritesGroupedBody`,
//! `FavoritesSectionHeader` du web : le segmenté « Regrouper : Aucun · Type · Visionnage · Genre ·
//! Décennie » dans le tiroir des filtres, puis la grille découpée en SECTIONS repliables. Les groupes viennent du
//! moteur (`userListPage` → `groups`) ; ici on ne fait que les poser.
use std::collections::HashMap;

use gpui::{AnyElement, Context, Div, Entity, SharedString, div, prelude::*, px};
use tentacle_client::{FavoritesGroupLabel, FavoritesGroupMode, UserListGroup};
use tentacle_gpui_kit::cards::TitleCard;
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, icon};

use super::ListPage;
use super::controls::{OnPick, Segment, segmented};
use super::query::{GROUP_MODES, group_key, store_group};
use crate::library::grid;

/// Le titre d'une section : le texte tel quel (un genre), sinon la clé de `favorites`.
fn group_title(label: &FavoritesGroupLabel) -> String {
    if let Some(text) = &label.text {
        return text.clone();
    }
    let key = format!("favorites:{}", label.key.unwrap_or_default());
    match &label.params {
        Some(params) => {
            let params: Vec<(&str, String)> = params
                .iter()
                .map(|(name, value)| (name.as_str(), value.clone()))
                .collect();
            i18n::tr_with(&key, &params)
        }
        None => i18n::tr(&key),
    }
}

/// « Regrouper » : l'intitulé (la pile), puis le segmenté de la bibliothèque.
pub(super) fn group_picker(mode: FavoritesGroupMode, on_pick: OnPick) -> Div {
    let p = theme::palette();
    let segments = GROUP_MODES
        .iter()
        .map(|(_, key, label)| Segment {
            key,
            label: i18n::tr(label),
            count: None,
            icon: None,
        })
        .collect();
    div()
        .flex()
        .items_center()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .flex_none()
                .items_center()
                .gap(px(6.0))
                .text_size(px(12.0))
                .font_weight(WEIGHT_SEMIBOLD)
                .text_color(p.text_tertiary)
                .child(icon(Icon::Stack, px(14.0), p.text_tertiary))
                .child(i18n::tr("favorites:groupBy")),
        )
        .child(segmented("favorites.group", segments, group_key(mode), on_pick))
}

/// L'en-tête d'une section : son titre, son compte en puce, un filet, le chevron qui la replie.
/// Toute la ligne est cliquable.
fn section_header(
    page: &ListPage,
    group: &UserListGroup,
    count: usize,
    first: bool,
    cx: &mut Context<ListPage>,
) -> Div {
    let p = theme::palette();
    let collapsed = page.collapsed.contains(&group.key);
    let name = SharedString::from(format!("favorites.section.{}", group.key));
    let key = group.key.clone();
    div().pb(px(12.0)).when(!first, |header| header.pt(px(24.0))).child(
        div()
            .id(name.clone())
            .relative()
            .children(bench::probe(name))
            .flex()
            .items_center()
            .gap(px(12.0))
            .py(px(4.0))
            .cursor_pointer()
            .on_click(cx.listener(move |page, _, _, cx| {
                if !page.collapsed.remove(&key) {
                    page.collapsed.insert(key.clone());
                }
                cx.notify();
            }))
            .child(
                div()
                    .min_w_0()
                    .text_color(p.text_primary)
                    .child(title(group_title(&group.label), TitleSize::D3).lines(1)),
            )
            .child(
                div()
                    .flex_none()
                    .px(px(8.0))
                    .rounded(theme::RADIUS_PILL)
                    .bg(p.fill_soft)
                    .text_size(px(12.0))
                    .line_height(px(20.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_secondary)
                    .child(count.to_string()),
            )
            .child(div().flex_1().h(px(1.0)).bg(p.border_subtle))
            .child(icon(
                if collapsed { Icon::CaretRight } else { Icon::CaretDown },
                px(18.0),
                p.text_tertiary,
            )),
    )
}

impl ListPage {
    pub(super) fn set_group(&mut self, mode: FavoritesGroupMode, cx: &mut Context<Self>) {
        store_group(mode, cx);
        self.collapsed.clear();
        self.set_query(|query| query.group = mode, cx);
    }

    /// Les sections : chaque groupe, ses affiches (les entités de la grille, retrouvées par clé ;
    /// un titre retiré d'ici n'y est plus). Une section repliée ne garde que son en-tête.
    pub(super) fn grouped_body(
        &self,
        groups: &[UserListGroup],
        shown: &[Entity<TitleCard>],
        columns: usize,
        stride: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let over = Self::watcher(cx);
        let mut sections: Vec<AnyElement> = Vec::new();
        let known: HashMap<&str, &Entity<TitleCard>> = shown.iter().map(|card| (card.read(cx).key(), card)).collect();
        let sorted: Vec<Vec<Entity<TitleCard>>> = groups
            .iter()
            .map(|group| {
                let found = group.cards.iter().filter_map(|model| known.get(model.key.as_str()));
                found.map(|card| (*card).clone()).collect()
            })
            .collect();
        for (group, cards) in groups.iter().zip(sorted) {
            if cards.is_empty() {
                continue;
            }
            sections.push(section_header(self, group, cards.len(), sections.is_empty(), cx).into_any_element());
            if self.collapsed.contains(&group.key) {
                continue;
            }
            let grid = if self.selecting {
                self.selectable_grid(&cards, columns, stride, cx)
            } else {
                grid::poster_grid(
                    &cards,
                    columns,
                    stride,
                    0..grid::row_count(cards.len(), columns),
                    &over,
                    None,
                    Vec::new(),
                )
            };
            sections.push(grid.into_any_element());
        }
        div().flex().flex_col().children(sections)
    }
}
