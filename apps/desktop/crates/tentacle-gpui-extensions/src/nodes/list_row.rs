//! UNE LIGNE d'une liste : image ou icône, titre et pastilles, sous-titre, phrase d'état en paragraphes, faits, logos,
//! progression — puis à droite ses contrôles (qui enregistrent aussitôt), son action principale, le menu « ⋯ » de ses
//! gestes et le chevron de son détail, qui se déplie dessous.
use gpui::{Context, Div, Window, div, prelude::*, px};
use tentacle_client::{ViewListItem, ViewThumb};
use tentacle_gpui_kit::components::{ButtonSize, ButtonVariant, check};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, icon};

use super::list::THUMB;
use crate::fields::FieldLayout;
use crate::pane::Pane;
use crate::pane::forms::FieldSink;
use crate::parts::paragraphs;
use crate::{look, media};

impl Pane {
    pub(super) fn list_row(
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
                // Une liste répète son geste à chaque ligne : il reste discret (le dégradé dit LE geste d'un écran).
                let variant = match look::button_variant(primary.tone) {
                    ButtonVariant::Danger => ButtonVariant::Danger,
                    _ => ButtonVariant::Soft,
                };
                tail = tail.child(self.action_button_as(primary, &scope, ButtonSize::Small, variant, cx));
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
        let aimed = item.open.clone().filter(|_| !selecting);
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
            .when(aimed.is_some(), |row| {
                row.on_hover(cx.listener(move |pane, hovered: &bool, _, cx| {
                    if *hovered {
                        pane.aim(aimed.as_ref(), cx);
                    }
                }))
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
