//! LA SÉLECTION de Ma liste et de Mes favoris — `useMultiSelect`, `SelectionToolbar`,
//! `SelectionBarFrame`, `CollectionRemovalConfirm` du web : « Sélectionner » met chaque titre sous
//! une case (grille comme liste, le clic coche au lieu d'ouvrir) ; une capsule flotte en bas — le
//! compte, « Tout sélectionner », « Annuler », « Retirer (N) » ; le retrait EN LOT se confirme.
use gpui::{Animation, AnimationExt, AnyElement, Context, Div, Entity, SharedString, div, prelude::*, px};
use tentacle_client::{AbsentFace, UserList};
use tentacle_gpui_kit::cards::TitleCard;
use tentacle_gpui_kit::components::{
    Button, ButtonSize, ButtonVariant, ConfirmSpec, check_over_image, confirm_dialog, float_bar, modal,
};
use tentacle_gpui_kit::{bench, engine, i18n, theme};

use super::{ListPage, absent};
use crate::library::grid;

impl ListPage {
    pub(super) fn enter_selection(&mut self, cx: &mut Context<Self>) {
        self.selecting = true;
        self.selected.clear();
        cx.notify();
        self.bar.update(cx, |_, cx| cx.notify());
    }

    pub(super) fn exit_selection(&mut self, cx: &mut Context<Self>) {
        self.selecting = false;
        self.selected.clear();
        cx.notify();
        self.bar.update(cx, |_, cx| cx.notify());
    }

    pub(super) fn toggle_selected(&mut self, target: String, cx: &mut Context<Self>) {
        if !self.selected.remove(&target) {
            self.selected.insert(target);
        }
        cx.notify();
    }

    /// Les titres montrés (leur cible de liste), dans l'ordre.
    fn shown_targets(&self, cx: &Context<Self>) -> Vec<String> {
        self.cards
            .iter()
            .map(|card| card.read(cx).model().list_target_id.clone())
            .filter(|target| !self.removed.contains(target))
            .collect()
    }

    /// La grille sous les cases : chaque affiche porte sa case, un clic la coche.
    pub(super) fn selectable_grid(
        &self,
        cards: &[Entity<TitleCard>],
        columns: usize,
        stride: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let lines = cards.chunks(columns.max(1)).enumerate().map(|(row, line)| {
            let line: Vec<AnyElement> = line
                .iter()
                .map(|card| {
                    let target = card.read(cx).model().list_target_id.clone();
                    let on = self.selected.contains(&target);
                    let name = SharedString::from(format!("list.select.{target}"));
                    div()
                        .relative()
                        .child(card.clone())
                        .child(
                            div()
                                .id(name.clone())
                                .absolute()
                                .inset_0()
                                .children(bench::probe(name))
                                .rounded(theme::RADIUS_LG)
                                .cursor_pointer()
                                .when(on, |layer| layer.border_2().border_color(theme::palette().accent))
                                .on_click(cx.listener(move |page, _, _, cx| page.toggle_selected(target.clone(), cx)))
                                .child(
                                    div()
                                        .absolute()
                                        .top(px(10.0))
                                        .left(px(10.0))
                                        .child(check_over_image(on)),
                                ),
                        )
                        .into_any_element()
                })
                .collect();
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(row as f32 * stride))
                .flex()
                .gap(px(grid::GAP))
                .children(line)
        });
        let total = grid::row_count(cards.len(), columns);
        div().relative().w_full().h(px(total as f32 * stride)).children(lines)
    }

    /// La capsule de la sélection, en bas de la fenêtre (`SelectionBarFrame` : l'encre pleine
    /// d'un avis et son ombre, sans flou).
    pub(super) fn selection_bar(&self, cx: &mut Context<Self>) -> Div {
        let count = self.selected.len();
        let actions = float_bar::gestures()
            .child(
                Button::new("list.select-all", i18n::tr("common:selectAll"))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Small)
                    .on_click(cx.listener(|page, _, _, cx| {
                        page.selected = page.shown_targets(cx).into_iter().collect();
                        cx.notify();
                    })),
            )
            .child(
                Button::new("list.select-cancel", i18n::tr("common:cancel"))
                    .variant(ButtonVariant::Soft)
                    .size(ButtonSize::Small)
                    .on_click(cx.listener(|page, _, _, cx| page.exit_selection(cx))),
            )
            .child(
                Button::new(
                    "list.select-remove",
                    i18n::tr_with("common:removeCount", &[("count", count.to_string())]),
                )
                .variant(ButtonVariant::Danger)
                .size(ButtonSize::Small)
                .disabled(count == 0)
                .on_click(cx.listener(|page, _, _, cx| page.confirm_removal(cx))),
            );
        let said = i18n::tr_with("common:selectedCount", &[("count", count.to_string())]);
        let bar = float_bar::bar("list.selection")
            .child(float_bar::count(said))
            .child(actions)
            // Elle monte de 12 en apparaissant. Calée en bas, elle descend par une marge NÉGATIVE (une
            // marge haute ne la bougerait pas).
            .with_animation(
                "list.selection-bar",
                Animation::new(theme::DURATION_MENU_IN).with_easing(theme::ease_out()),
                |capsule, t| capsule.opacity(t).mb(px(-12.0 * (1.0 - t))),
            );
        float_bar::at_foot(px(24.0), bar)
    }

    /// Le retrait EN LOT se confirme (« Retirer N titres de Ma liste ? »), puis part au moteur.
    fn confirm_removal(&mut self, cx: &mut Context<Self>) {
        let count = self.selected.len();
        if count == 0 {
            return;
        }
        let list = self.list;
        let title = match list {
            UserList::Watchlist => "common:removeFromWatchlistTitle",
            UserList::Favorites => "common:removeFromFavoritesTitle",
        };
        let spec = ConfirmSpec {
            title: i18n::tr_with(title, &[("count", count.to_string())]).into(),
            message: i18n::tr("common:removeFromCollectionBody").into(),
            confirm: i18n::tr_with("common:removeCount", &[("count", count.to_string())]).into(),
            cancel: i18n::tr("common:cancel").into(),
            danger: true,
        };
        let page = cx.entity().downgrade();
        // Chaque titre et, à la demande, de quoi le redire au serveur.
        let targets: Vec<(String, Option<AbsentFace>)> = (self.cards.iter())
            .map(|card| card.read(cx).model())
            .filter(|card| self.selected.contains(&card.list_target_id))
            .map(|card| {
                let face = absent::key_of(card).map(|_| absent::face_of(card));
                (card.list_target_id.clone(), face)
            })
            .collect();
        confirm_dialog(cx, spec, move |_, _, cx| {
            modal::close(cx);
            let client = engine::client(cx);
            let targets = targets.clone();
            page.update(cx, |page, cx| {
                page.removed.extend(targets.iter().map(|(target, _)| target.clone()));
                page.exit_selection(cx);
            })
            .ok();
            let page = page.clone();
            cx.spawn(async move |cx| {
                for (target, face) in targets {
                    if !absent::write(&client, list, &target, face, false).await {
                        page.update(cx, |page, cx| page.give_back(&target, cx)).ok();
                    }
                }
            })
            .detach();
        });
    }
}
