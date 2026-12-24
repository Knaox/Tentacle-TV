//! LA SÉLECTION de Ma liste et de Mes favoris — `useMultiSelect`, `SelectionToolbar`,
//! `SelectionBarFrame`, `CollectionRemovalConfirm` du web : « Sélectionner » met chaque titre sous
//! une case (grille comme liste, le clic coche au lieu d'ouvrir) ; une capsule flotte en bas — le
//! compte, « Tout sélectionner », « Annuler », « Retirer (N) » ; le retrait EN LOT se confirme.
use gpui::{Animation, AnimationExt, AnyElement, Context, Div, Entity, SharedString, div, prelude::*, px};
use tentacle_client::{UserDataToggle, UserList};
use tentacle_gpui_kit::cards::TitleCard;
use tentacle_gpui_kit::cards::ask::set_user_data;
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, ConfirmSpec, confirm_dialog, modal};
use tentacle_gpui_kit::glass::{self, GlassSpec};
use tentacle_gpui_kit::paint::frost::Grade;
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, engine, i18n, icon};

use super::ListPage;
use crate::library::grid;

/// La case d'un titre (`.ui-check`) : vide au repos, pleine à l'accent cochée.
pub(super) fn check_mark(on: bool) -> Div {
    let p = theme::palette();
    let white = theme::hex_alpha(0xFFFFFF, 1.0);
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .size(px(22.0))
        .rounded(theme::RADIUS_PILL)
        .border_2()
        .border_color(if on { p.accent } else { white })
        .bg(if on { p.accent } else { theme::hex_alpha(0x000000, 0.35) })
        .when(on, |mark| mark.child(icon(Icon::CheckBold, px(13.0), white)))
}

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
                                .child(div().absolute().top(px(10.0)).left(px(10.0)).child(check_mark(on))),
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
        let p = theme::palette();
        let count = self.selected.len();
        let actions = div()
            .flex()
            .items_center()
            .gap(px(6.0))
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
        div()
            .absolute()
            .left_0()
            .right_0()
            .bottom(px(24.0))
            .flex()
            .justify_center()
            .child(
                glass::surface("list.selection", GlassSpec::surface().radius(24.0))
                    .flex()
                    .items_center()
                    .gap(px(20.0))
                    .py(px(8.0))
                    .pl(px(20.0))
                    .pr(px(8.0))
                    .plate(px(24.0), Grade::Deep)
                    .shadow(theme::shadow_dropdown())
                    .child(
                        div()
                            .text_size(px(14.0))
                            .font_weight(WEIGHT_SEMIBOLD)
                            .text_color(p.text_primary)
                            .child(i18n::tr_with("common:selectedCount", &[("count", count.to_string())])),
                    )
                    .child(actions)
                    // `selectionBarIn` du web : elle monte de 12 en apparaissant. Calée en bas, elle
                    // descend par une marge NÉGATIVE (une marge haute ne la bougerait pas).
                    .with_animation(
                        "list.selection-bar",
                        Animation::new(theme::DURATION_MENU_IN).with_easing(theme::ease_out()),
                        |capsule, t| capsule.opacity(t).mb(px(-12.0 * (1.0 - t))),
                    ),
            )
    }

    /// Le retrait EN LOT se confirme (« Retirer N titres de Ma liste ? »), puis part au moteur.
    fn confirm_removal(&mut self, cx: &mut Context<Self>) {
        let count = self.selected.len();
        if count == 0 {
            return;
        }
        let (title, toggle) = match self.list {
            UserList::Watchlist => ("common:removeFromWatchlistTitle", UserDataToggle::Watchlist),
            UserList::Favorites => ("common:removeFromFavoritesTitle", UserDataToggle::Favorite),
        };
        let spec = ConfirmSpec {
            title: i18n::tr_with(title, &[("count", count.to_string())]).into(),
            message: i18n::tr("common:removeFromCollectionBody").into(),
            confirm: i18n::tr_with("common:removeCount", &[("count", count.to_string())]).into(),
            cancel: i18n::tr("common:cancel").into(),
            danger: true,
        };
        let page = cx.entity().downgrade();
        let targets: Vec<String> = self.selected.iter().cloned().collect();
        confirm_dialog(cx, spec, move |_, _, cx| {
            modal::close(cx);
            let client = engine::client(cx);
            let targets = targets.clone();
            page.update(cx, |page, cx| {
                page.removed.extend(targets.iter().cloned());
                page.exit_selection(cx);
            })
            .ok();
            let page = page.clone();
            cx.spawn(async move |cx| {
                for target in &targets {
                    if set_user_data(&client, toggle, target, false).await.is_err() {
                        page.update(cx, |page, cx| {
                            page.removed.remove(target);
                            cx.notify();
                        })
                        .ok();
                    }
                }
            })
            .detach();
        });
    }
}
