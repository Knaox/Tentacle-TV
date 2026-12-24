//! La PAGE SUIVANTE d'une liste ou d'une grille (`more`) : demandée quand la fin de la collection
//! APPROCHE du bas de la fenêtre (un repère mesuré à chaque image, sans connaître le défilement de
//! l'hôte), ou par « Afficher plus ». Les éléments lus s'ajoutent à ceux de la vue ; un changement
//! d'état de la vue les oublie.
use gpui::{Context, Div, canvas, div, prelude::*, px};
use tentacle_client::{MoreKind, ViewMore, ViewMorePage};
use tentacle_gpui_kit::carry::watch_below;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant};
use tentacle_gpui_kit::{engine, t, theme};

use crate::ask;
use crate::look;
use crate::pane::Pane;
use crate::parts::spinner;

/// La page suivante se demande quand la fin de la collection est à moins de cela du bas de la fenêtre.
const APPROACH: f32 = 700.0;

impl Pane {
    /// La page suivante à demander pour cette collection : celle de la dernière page lue, sinon
    /// celle de la vue.
    pub(super) fn next_more(&self, key: &str, declared: Option<&ViewMore>) -> Option<ViewMore> {
        match self.ui.more.get(key) {
            Some(state) if state.advanced => state.next.clone(),
            _ => declared.cloned(),
        }
    }

    fn load_more(&mut self, key: &str, more: ViewMore, kind: MoreKind, cx: &mut Context<Self>) {
        let state = self.ui.more.entry(key.to_owned()).or_default();
        if state.loading {
            return;
        }
        state.loading = true;
        state.failed = false;
        cx.notify();
        let client = engine::client(cx);
        let (plugin_id, owner) = (self.address.plugin_id.clone(), key.to_owned());
        // L'état de la vue au départ : une réponse arrivée après un changement d'onglet est jetée.
        let state_then = self.state();
        cx.spawn(async move |pane, cx| {
            let answer = ask::more(&client, plugin_id, more, kind).await;
            let _ = pane.update(cx, |pane, cx| {
                if pane.state() != state_then {
                    return;
                }
                let state = pane.ui.more.entry(owner).or_default();
                state.loading = false;
                match answer {
                    Ok(ViewMorePage::List { items, more }) => {
                        state.list.extend(items);
                        state.next = more;
                        state.advanced = true;
                    }
                    Ok(ViewMorePage::Grid { items, more }) => {
                        state.grid.extend(items);
                        state.next = more;
                        state.advanced = true;
                    }
                    Err(_) => state.failed = true,
                }
                pane.keep_more(cx);
                cx.notify();
            });
        })
        .detach();
    }

    /// Le pied d'une collection qui a une suite : le repère d'approche et « Afficher plus ».
    pub(super) fn more_footer(
        &mut self,
        key: &str,
        declared: Option<&ViewMore>,
        kind: MoreKind,
        cx: &mut Context<Self>,
    ) -> Option<Div> {
        let more = self.next_more(key, declared)?;
        let (loading, failed) = self
            .ui
            .more
            .get(key)
            .map_or((false, false), |state| (state.loading, state.failed));
        let p = theme::palette();
        let mut footer = div().w_full().py(px(16.0)).flex().justify_center();
        if loading {
            return Some(footer.child(spinner(look::id(key, "more-ring"), 20.0, p.text_tertiary)));
        }
        // Après un refus, plus de demande automatique : le bouton seul redemande.
        if !failed {
            let (me, owner, wanted) = (cx.weak_entity(), key.to_owned(), more.clone());
            footer = footer.child(
                canvas(
                    move |bounds, window, cx| {
                        watch_below(bounds, APPROACH, window);
                        if bounds.top() < window.viewport_size().height + px(APPROACH) {
                            let (me, owner, wanted) = (me.clone(), owner.clone(), wanted.clone());
                            cx.defer(move |cx| {
                                let _ = me.update(cx, |pane, cx| pane.load_more(&owner, wanted, kind, cx));
                            });
                        }
                    },
                    |_, (), _, _| {},
                )
                .absolute()
                .size(px(1.0)),
            );
        }
        let owner = key.to_owned();
        Some(
            footer.relative().child(
                Button::new(look::id(key, "more"), t!("extensionViews:more"))
                    .variant(ButtonVariant::Soft)
                    .size(ButtonSize::Small)
                    .on_click(cx.listener(move |pane, _, _, cx| pane.load_more(&owner, more.clone(), kind, cx))),
            ),
        )
    }
}
