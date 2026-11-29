//! Les FILTRES : des champs dont les valeurs sont des clés de l'état de la vue. Deux poses :
//!
//! - `live` (ou sans section titrée) : une BARRE D'OUTILS dans la page — chaque changement relit
//!   la vue (un champ de texte attend son anti-rebond) ;
//! - à appliquer, en sections titrées : le bouton « Filtres avancés » (il dit combien sont posés)
//!   ouvre le PANNEAU latéral — les sections se replient, repliées elles disent leur résumé, et
//!   « Voir N résultats » applique tout d'un coup.
use gpui::{AnyElement, Context, Div, div, prelude::*, px};
use tentacle_client::{ViewFieldKind, ViewFilterSection};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::theme::{self, WEIGHT_BOLD, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, icon, t};

use crate::fields::{FieldLayout, is_posed};
use crate::pane::Pane;
use crate::pane::forms::FieldSink;
use crate::pane::ui::FilterPanel;
use crate::{filter_sheet, look};

/// La portée d'une section : la place du nœud, son rang et les clés de ses champs — deux onglets
/// qui posent des filtres au même endroit de la vue ne se prêtent pas leurs saisies.
fn section_scope(key: &str, index: usize, section: &ViewFilterSection) -> String {
    let keys: Vec<&str> = section.fields.iter().map(|field| field.key.as_str()).collect();
    format!("filters:{key}:{index}:{}", keys.join(","))
}

impl Pane {
    pub(super) fn filters_node(
        &mut self,
        key: &str,
        sections: &[ViewFilterSection],
        result_count: Option<u32>,
        live: bool,
        row: bool,
        cx: &mut Context<Self>,
    ) -> Div {
        let panel = !live && sections.iter().any(|section| section.title.is_some());
        if !panel {
            // Dans une rangée d'outils (`row`) : le champ y prend sa part, compact ; sinon toute la largeur.
            // Une recherche y prend 200 à 384 (`flex-1 sm:max-w-sm`) ; un sélecteur, sa taille.
            let search = sections
                .iter()
                .flat_map(|section| section.fields.iter())
                .any(|field| field.kind == ViewFieldKind::Search);
            let (layout, mut bar) = if row {
                let bar = div().flex().items_center().gap(px(8.0));
                let bar = if search {
                    bar.flex_1().min_w(px(200.0)).max_w(px(384.0))
                } else {
                    bar.flex_none()
                };
                (FieldLayout::Row, bar)
            } else {
                (FieldLayout::Toolbar, div().w_full().flex().flex_col().gap(px(10.0)))
            };
            for (index, section) in sections.iter().enumerate() {
                let sink = FieldSink::Filters {
                    key: key.to_owned(),
                    live,
                };
                let scope = section_scope(key, index, section);
                bar = bar.child(self.field_set(&scope, &section.fields, layout, sink, cx));
            }
            if !live {
                bar = bar.child(self.filters_foot(key, result_count, false, cx));
            }
            return bar;
        }
        // Le panneau : ses sections sont gardées pour la feuille, qui les dessine par ce volet.
        self.ui.panels.insert(
            key.to_owned(),
            FilterPanel {
                sections: sections.to_vec(),
                result_count,
            },
        );
        let set = self.filters_set(key, sections, cx);
        // Le bouton dit combien de filtres sont posés, et se teinte quand il y en a : un filtre
        // oublié ne se cache pas derrière un bouton gris.
        let label = if set > 0 {
            format!("{}  {set}", t!("common:advancedFilters"))
        } else {
            t!("common:advancedFilters")
        };
        let (me, owner) = (cx.entity(), key.to_owned());
        let button = Button::new(look::id(key, "filters"), label)
            .icon(Icon::FilterLinesGlyph)
            .variant(if set > 0 {
                ButtonVariant::Accent
            } else {
                ButtonVariant::Soft
            })
            .on_click(move |_, _, cx| filter_sheet::open(me.clone(), owner.clone(), cx));
        div()
            .relative()
            .flex()
            .children(bench::probe("ext.filters"))
            .child(button)
    }

    /// Combien de sections ont un filtre POSÉ (autre chose que son repos, saisi ou servi).
    fn filters_set(&mut self, key: &str, sections: &[ViewFilterSection], cx: &mut Context<Self>) -> usize {
        sections
            .iter()
            .enumerate()
            .filter(|(index, section)| {
                let scope = section_scope(key, *index, section);
                section
                    .fields
                    .iter()
                    .any(|field| is_posed(field, &self.control_value(&scope, field, cx)))
            })
            .count()
    }

    /// Le pied de filtres à appliquer : « Voir N résultats » (ou « Appliquer ») et « Effacer ».
    fn filters_foot(&mut self, key: &str, result_count: Option<u32>, closes: bool, cx: &mut Context<Self>) -> Div {
        let pending = self.filters_pending(key, cx);
        let label = match result_count {
            Some(count) => t!("extensionViews:results", count = count),
            None => t!("extensionViews:apply"),
        };
        let (apply_key, clear_key) = (key.to_owned(), key.to_owned());
        div()
            .flex()
            .items_center()
            .gap(px(8.0))
            .child(
                Button::new(look::id(key, "apply"), label)
                    .variant(if pending {
                        ButtonVariant::Solid
                    } else {
                        ButtonVariant::Soft
                    })
                    .size(if closes { ButtonSize::Medium } else { ButtonSize::Small })
                    .on_click(cx.listener(move |pane, _, _, cx| {
                        pane.apply_filters(&apply_key, cx);
                        if closes {
                            filter_sheet::close(cx);
                        }
                    })),
            )
            .child(
                Button::new(look::id(key, "clear"), t!("extensionViews:clear"))
                    .variant(ButtonVariant::Ghost)
                    .size(if closes { ButtonSize::Medium } else { ButtonSize::Small })
                    .on_click(cx.listener(move |pane, _, _, cx| pane.clear_filters(&clear_key, cx))),
            )
    }

    /// Le contenu du PANNEAU des filtres (dessiné dans la feuille latérale) : ses sections
    /// repliables, puis son pied. `None` : la vue n'a plus ces filtres.
    pub(crate) fn filters_panel(&mut self, key: &str, cx: &mut Context<Self>) -> Option<AnyElement> {
        let panel = self.ui.panels.get(key)?;
        let (sections, result_count) = (panel.sections.clone(), panel.result_count);
        let p = theme::palette();
        let mut column = div().w_full().flex().flex_col();
        for (index, section) in sections.iter().enumerate() {
            let scope = section_scope(key, index, section);
            let sink = FieldSink::Filters {
                key: key.to_owned(),
                live: false,
            };
            let set = self.field_set(&scope, &section.fields, FieldLayout::Panel, sink, cx);
            let fold_key = format!("{key}.f{index}");
            let (declared, folded) = (section.collapsed, self.ui.is_collapsed(&fold_key, section.collapsed));
            let posed = section
                .fields
                .iter()
                .any(|field| is_posed(field, &self.control_value(&scope, field, cx)));
            let mut head = div()
                .id(look::id(&fold_key, "head"))
                .w_full()
                .h(px(52.0))
                .flex()
                .items_center()
                .gap(px(10.0))
                .cursor_pointer()
                .child(
                    div()
                        .flex_1()
                        .text_size(px(15.0))
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .child(section.title.clone().unwrap_or_default()),
                );
            if posed {
                head = head.child(div().size(px(8.0)).rounded(theme::RADIUS_PILL).bg(p.accent));
            }
            if let Some(summary) = section.summary.as_ref().filter(|_| folded) {
                head = head.child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(WEIGHT_MEDIUM)
                        .text_color(p.text_tertiary)
                        .child(summary.clone()),
                );
            }
            head = head
                .child(icon(
                    if folded { Icon::CaretDown } else { Icon::CaretUp },
                    px(14.0),
                    p.text_tertiary,
                ))
                .on_click(cx.listener(move |pane, _, _, cx| {
                    let now = pane.ui.is_collapsed(&fold_key, declared);
                    pane.ui.collapsed.insert(fold_key.clone(), !now);
                    cx.notify();
                }));
            let mut block = div()
                .w_full()
                .flex()
                .flex_col()
                .when(index > 0, |block| block.border_t_1().border_color(p.border_subtle))
                .child(head);
            if !folded {
                block = block.child(div().w_full().pb(px(16.0)).child(set));
            }
            column = column.child(block);
        }
        let title = div()
            .text_size(px(20.0))
            .font_weight(WEIGHT_BOLD)
            .text_color(p.text_primary)
            .child(t!("common:advancedFilters"));
        Some(
            div()
                .w_full()
                .p(px(24.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .children(bench::probe("ext.filters.panel"))
                .child(title)
                .child(column)
                .child(div().mt(px(8.0)).child(self.filters_foot(key, result_count, true, cx)))
                .into_any_element(),
        )
    }
}
