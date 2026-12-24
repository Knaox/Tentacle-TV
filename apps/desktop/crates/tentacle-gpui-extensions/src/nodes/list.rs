//! La LISTE : des lignes — image ou icône, titre et pastilles, sous-titre, phrase d'état en
//! paragraphes, faits, logos, progression — puis à droite ses contrôles (qui enregistrent aussitôt),
//! son action principale, le menu « ⋯ » de ses gestes et le chevron de son détail dépliable.
use gpui::{Context, Div, Window, div, prelude::*, px};
use tentacle_client::{MoreKind, ViewListItem, ViewNode, ViewThumb};
use tentacle_gpui_kit::components::{ButtonSize, ButtonVariant, check};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, icon};

use crate::fields::FieldLayout;
use crate::pane::forms::FieldSink;
use crate::pane::{Pane, rows};
use crate::parts::paragraphs;
use crate::{look, media};

/// La largeur à partir de laquelle une liste à affiches se met sur deux colonnes, et l'écart entre elles.
const PAIRS_FROM: f32 = 860.0;
const PAIRS_GAP: f32 = 16.0;

/// Le côté de la vignette d'une ligne.
pub(super) const THUMB: f32 = 56.0;

impl Pane {
    pub(super) fn list_node(&mut self, key: &str, node: &ViewNode, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let ViewNode::List {
            items,
            empty,
            more,
            select,
            thumb,
            look,
            ..
        } = node
        else {
            return div();
        };
        let extra: Vec<ViewListItem> = self.ui.more.get(key).map(|more| more.list.clone()).unwrap_or_default();
        // Dans une carte, la liste SERRÉE (`list_compact.rs`) : des lignes jointives séparées d'un filet.
        let compact = super::list_compact::in_card();
        let mut list = div()
            .w_full()
            .flex()
            .flex_col()
            .when(!compact, |list| list.gap(px(6.0)));
        if items.is_empty() && extra.is_empty() {
            return match empty {
                Some(empty) => list.child(self.empty_block(key, empty, cx)),
                None => list,
            };
        }
        list = list
            .children(self.collection_head(key, select.as_ref(), cx))
            .children(self.selection_bar(key, select.as_ref(), cx));
        // Des affiches qui arrivent : le mur (sa largeur se mesure ; à la première image, celle de la page).
        if !compact && super::arrivals::is_wall(*look, *thumb, items) {
            let width = self.block_width(key, window);
            let all: Vec<&ViewListItem> = items.iter().chain(extra.iter()).collect();
            return list
                .relative()
                .child(self.width_probe(key, cx))
                .child(self.arrivals(key, &all, width, window, cx))
                .children(self.more_footer(key, more.as_ref(), MoreKind::List, cx));
        }
        // Une liste à affiches d'une page large se lit sur DEUX colonnes, si ses phrases sont courtes.
        let width = self.block_width(key, window);
        let short = |item: &ViewListItem| {
            item.controls.is_empty()
                && item
                    .text
                    .as_ref()
                    .is_none_or(|text| !text.contains('\n') && text.chars().count() <= 120)
        };
        let pairs = !compact && *thumb == ViewThumb::Poster && width >= PAIRS_FROM && items.iter().all(short);
        let p = theme::palette();
        // Une longue liste se FENÊTRE : loin de l'écran, une ligne n'est qu'une cale de sa hauteur (H-5).
        let places = (items.len() + extra.len() >= rows::MIN_ROWS).then(|| self.ui.rows.clone());
        // Une liste à vignettes garde la place de chacune : une ligne sans image a son cadre (retour du 05/12).
        let framed = items.iter().chain(extra.iter()).any(|item| item.image.is_some());
        let mut rows: Vec<Div> = Vec::with_capacity(items.len() + extra.len());
        for (index, item) in items.iter().chain(extra.iter()).enumerate() {
            let row = match &places {
                Some(places) => {
                    let scope = format!("{key}/{}", item.id);
                    let far = places.far_height(&scope, window);
                    let row = match far {
                        Some(height) => div().w_full().flex_none().h(px(height)),
                        None => self.list_row(key, item, (*thumb, framed), compact, window, cx),
                    };
                    row.relative().child(places.probe(scope, far.is_some(), window))
                }
                None => self.list_row(key, item, (*thumb, framed), compact, window, cx),
            };
            let row = row.when(compact && index > 0, |row| {
                row.border_t_1().border_color(p.border_subtle)
            });
            rows.push(if pairs {
                row.flex_none().w(px(((width - PAIRS_GAP) / 2.0).floor()))
            } else {
                row
            });
        }
        list = if pairs {
            list.relative().child(self.width_probe(key, cx)).child(
                div()
                    .w_full()
                    .flex()
                    .flex_wrap()
                    .items_start()
                    .gap_x(px(PAIRS_GAP))
                    .gap_y(px(6.0))
                    .children(rows),
            )
        } else {
            list.relative().child(self.width_probe(key, cx)).children(rows)
        };
        list.children(self.more_footer(key, more.as_ref(), MoreKind::List, cx))
    }

    fn list_row(
        &mut self,
        key: &str,
        item: &ViewListItem,
        // La forme des vignettes, et si la liste en a (une ligne sans image garde alors son cadre).
        (thumb, framed): (ViewThumb, bool),
        compact: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let p = theme::palette();
        let scope = format!("{key}/{}", item.id);
        let selecting = self.is_selecting(key);
        let chosen = selecting && self.ui.selected.contains(&item.id);
        let expandable = !item.detail.is_empty();
        let expanded = expandable && self.ui.expanded.contains(&scope);

        let lead = super::list_thumb::lead(&scope, item, thumb, framed, cx);

        let mut words = if compact {
            super::list_compact::compact_words(item)
        } else {
            // L'ordre de la référence : le titre, sa méta, PUIS les pastilles d'état sur leur ligne.
            let mut words = div().min_w_0().flex_1().flex().flex_col().gap(px(3.0)).child(
                div()
                    .min_w_0()
                    .text_size(px(15.0))
                    .line_height(px(21.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(item.title.clone()),
            );
            if let Some(subtitle) = &item.subtitle {
                words = words.child(
                    div()
                        .text_size(px(13.0))
                        .line_height(px(18.0))
                        .text_color(p.text_secondary)
                        .child(subtitle.clone()),
                );
            }
            // Une phrase d'état d'UNE ligne se lit À CÔTÉ de sa pastille (`RequestRow` : « ⏱ Demandé  Pas encore
            // trouvé… ») ; un texte de plusieurs paragraphes reste dessous.
            let inline = item
                .text
                .as_ref()
                .filter(|text| !item.badges.is_empty() && !text.contains('\n'));
            if let Some(badges) = look::badges(&item.badges) {
                let phrase = inline.map(|text| {
                    div()
                        .min_w_0()
                        .text_size(px(14.0))
                        .line_height(px(20.0))
                        .text_color(p.text_secondary)
                        .child(text.clone())
                });
                words = words.child(badges.mt(px(3.0)).gap(px(8.0)).children(phrase));
            }
            if let Some(text) = item.text.as_ref().filter(|_| inline.is_none()) {
                words = words.child(
                    div()
                        .text_size(px(13.0))
                        .line_height(px(19.0))
                        .text_color(p.text_tertiary)
                        .child(paragraphs(text, 2.0, None)),
                );
            }
            if let Some(line) = look::meta_line(&item.meta) {
                words = words.child(
                    div()
                        .text_size(px(12.0))
                        .font_weight(WEIGHT_MEDIUM)
                        .text_color(p.text_tertiary)
                        .child(line),
                );
            }
            words
        };
        words = words.children(media::logos(&scope, &item.logos, 20.0, 6, cx).map(|row| row.mt(px(2.0))));
        if let Some(progress) = &item.progress {
            words = words.child(div().mt(px(4.0)).child(self.progress_bar(progress, false)));
        }

        // UN seul geste (et pas d'action en tête) : il se montre sous les mots, discret, au lieu d'un « ⋯ » qui ne
        // cacherait qu'une entrée (« 🗑 Abandonner » de la page de l'extension de musique).
        let single = (!selecting && item.primary.is_none() && item.actions.len() == 1).then(|| item.actions[0].clone());
        if let Some(action) = &single {
            let button = self.action_button_as(action, &scope, ButtonSize::Small, ButtonVariant::Ghost, cx);
            words = words.child(div().mt(px(6.0)).flex().child(button));
        }
        let mut tail = div().flex_none().flex().items_center().gap(px(8.0));
        if compact {
            tail = tail.children(super::list_compact::compact_badges(item));
        }
        if !selecting {
            if !item.controls.is_empty() {
                let change = item
                    .controls
                    .iter()
                    .find_map(|control| control.change.as_deref().cloned());
                let sink = change.map_or(FieldSink::None, |change| FieldSink::Control { change });
                let set = self.field_set(&format!("ctl:{scope}"), &item.controls, FieldLayout::Inline, sink, cx);
                tail = tail.child(set);
            }
            if let Some(primary) = &item.primary {
                tail = tail.child(self.action_button_sized(primary, &scope, ButtonSize::Small, cx));
            }
            if single.is_none() {
                tail = tail.children(self.action_menu(&item.actions, &scope, cx));
            }
        }
        if expandable {
            // Le chevron du détail : son propre bouton (une ligne qui s'OUVRE garde son détail atteignable).
            let fold_scope = scope.clone();
            tail = tail.child(
                div()
                    .id(look::id(&scope, "fold"))
                    .size(px(32.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_PILL)
                    .cursor_pointer()
                    .hover(move |style| style.bg(p.fill_soft))
                    .child(icon(
                        if expanded { Icon::CaretUp } else { Icon::CaretDown },
                        px(16.0),
                        p.text_tertiary,
                    ))
                    .on_click(cx.listener(move |pane, _, _, cx| {
                        cx.stop_propagation();
                        if !pane.ui.expanded.remove(&fold_scope) {
                            pane.ui.expanded.insert(fold_scope.clone());
                        }
                        cx.notify();
                    })),
            );
        }

        let (toggle_scope, item_id, open) = (scope.clone(), item.id.clone(), item.open.clone());
        let row = div()
            .id(look::id(&scope, "row"))
            .w_full()
            .when(compact, |row| row.py(px(12.0)).items_start().gap(px(16.0)))
            .when(!compact, |row| {
                row.px(px(12.0))
                    .py(px(10.0))
                    .items_center()
                    .gap(px(14.0))
                    .rounded(theme::RADIUS_LG)
            })
            .flex()
            .children(bench::probe(format!("ext.item.{}", item.id)))
            .when(selecting, |row| row.child(check(chosen)))
            .children(lead)
            .child(words)
            .child(tail)
            .when(chosen, |row| row.bg(p.accent_soft))
            .when(selecting || expandable || open.is_some(), |row| {
                row.cursor_pointer().hover(move |style| style.bg(p.fill_faint))
            })
            .on_click(cx.listener(move |pane, _, _, cx| {
                if pane.ui.selecting.is_some() {
                    pane.ui.toggle_selected(&item_id);
                    cx.notify();
                } else if let Some(open) = &open {
                    pane.act(open, &toggle_scope, Default::default(), None, cx);
                } else if expandable {
                    if !pane.ui.expanded.remove(&toggle_scope) {
                        pane.ui.expanded.insert(toggle_scope.clone());
                    }
                    cx.notify();
                }
            }));
        let mut block = div().w_full().flex().flex_col().child(row);
        if expanded {
            // Le détail : en retrait sous la ligne, à la place de sa vignette.
            let detail = self.nodes(&item.detail, &format!("{scope}.d"), 0, window, cx);
            block = block.child(
                div()
                    .w_full()
                    .pl(px(12.0 + THUMB + 14.0))
                    .pr(px(12.0))
                    .pb(px(12.0))
                    .flex()
                    .flex_col()
                    .gap(px(12.0))
                    .children(detail),
            );
        }
        block
    }
}
