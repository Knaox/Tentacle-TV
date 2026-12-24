//! LA BARRE DE LA SÉLECTION : elle flotte au pied de la page tant qu'on choisit, dit combien de place on
//! récupère, et porte les gestes groupés.
use gpui::{
    Anchor, AnyElement, App, Div, Entity, MouseDownEvent, SharedString, Window, anchored, deferred, div, prelude::*, px,
};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, Chip, IconButton, MenuItem, menu};
use tentacle_gpui_kit::glass::{self, GlassSpec};
use tentacle_gpui_kit::paint::frost::Grade;
use tentacle_gpui_kit::theme::{self, WEIGHT_650};
use tentacle_gpui_kit::{Icon, bench, i18n, page, t};

use super::Shelf;
use super::tile::Picked;
use crate::keep::parts::DELAYS;
use crate::pages::words::size;

/// Sous cette largeur de page, les gestes secondaires n'ont plus que leur icône.
const TIGHT: f32 = 860.0;

/// Un geste sur les affiches.
fn act(
    shelf: &Entity<Shelf>,
    act: impl Fn(&mut Shelf, &mut gpui::Context<Shelf>) + 'static,
) -> impl Fn(&gpui::ClickEvent, &mut Window, &mut App) + 'static {
    let shelf = shelf.clone();
    move |_, _, cx| shelf.update(cx, |shelf, cx| act(shelf, cx))
}

/// « Supprimer après visionnage », et son menu AU-DESSUS de la barre : elle n'affiche aucun réglage commun (les
/// titres retenus peuvent en avoir cinq), elle en applique un.
fn auto_delete(shelf: &Entity<Shelf>, open: bool, count: usize, tight: bool) -> Div {
    let label = i18n::tr("downloads:autoDeleteAfterWatch");
    let turn = act(shelf, |shelf, cx| {
        shelf.menu = !shelf.menu;
        cx.notify();
    });
    let id = "offline.select.autodelete";
    let trigger: AnyElement = if tight {
        IconButton::new(id, Icon::Hourglass)
            .size(ButtonSize::Small)
            .variant(ButtonVariant::Soft)
            .title(label)
            .disabled(count == 0)
            .on_click(turn)
            .into_any_element()
    } else {
        Button::new(id, label)
            .size(ButtonSize::Small)
            .icon(Icon::Hourglass)
            .disabled(count == 0)
            .on_click(turn)
            .into_any_element()
    };
    let choices = open.then(|| {
        let mut list = menu().child(
            MenuItem::new("offline.select.autodelete.off", i18n::tr("downloads:autoDeleteOff"))
                .on_click(act(shelf, |shelf, cx| shelf.auto_delete(None, cx))),
        );
        for (minutes, key) in DELAYS {
            list = list.child(
                MenuItem::new(
                    SharedString::from(format!("offline.select.autodelete.{minutes}")),
                    i18n::tr(key),
                )
                .on_click(act(shelf, move |shelf, cx| shelf.auto_delete(Some(minutes), cx))),
            );
        }
        let shelf = shelf.clone();
        let list = div()
            .id("offline.select.autodelete.menu")
            .occlude()
            .mb(px(10.0))
            .on_mouse_down_out(move |_: &MouseDownEvent, _, cx| {
                shelf.update(cx, |shelf, cx| {
                    shelf.menu = false;
                    cx.notify();
                });
            })
            .child(list);
        div().absolute().top_0().left_0().child(
            deferred(
                anchored()
                    .anchor(Anchor::BottomLeft)
                    .snap_to_window_with_margin(px(8.0))
                    .child(list),
            )
            .with_priority(1),
        )
    });
    div().relative().child(trigger).children(choices)
}

impl Shelf {
    /// La barre, tant qu'on choisit.
    pub fn bar(shelf: &Entity<Self>, window: &Window, cx: &App) -> Option<AnyElement> {
        let p = theme::palette();
        let this = shelf.read(cx);
        let selection = this.selection.as_ref()?;
        let (count, model) = (selection.len(), &this.model);
        let tight = f32::from(page::width(window)) < TIGHT;
        let every = model.every();
        let whole = this.picked(&every) == Some(Picked::All);
        let watched = model.watched.clone();
        let lit = this.picked(&watched) == Some(Picked::All);
        let said = if count == 0 {
            (i18n::tr("mueDownloads:pickNone"), None)
        } else {
            (
                t!("downloads:selectedCount", count = count),
                Some(t!("mueDownloads:freed", size = size(model.weight(selection)))),
            )
        };
        let words = div()
            .flex_none()
            .pr(px(6.0))
            .line_height(px(18.0))
            .child(
                div()
                    .text_size(px(14.0))
                    .font_weight(WEIGHT_650)
                    .text_color(p.text_primary)
                    .child(said.0),
            )
            .children(
                said.1
                    .map(|freed| div().text_size(px(13.0)).text_color(p.text_secondary).child(freed)),
            );
        let all = Chip::new("offline.select.all", i18n::tr("downloads:filterAll"))
            .on(whole)
            .on_click(act(shelf, move |shelf, cx| shelf.toggle_group(&every, cx)));
        let already = (!watched.is_empty()).then(|| {
            Chip::new("offline.select.watched", i18n::tr("mueDownloads:pickWatched"))
                .count(watched.len())
                .on(lit)
                .on_click(act(shelf, move |shelf, cx| shelf.toggle_group(&watched, cx)))
        });
        let remove = Button::new("offline.select.delete", i18n::tr("downloads:deleteConfirm"))
            .variant(ButtonVariant::Danger)
            .size(ButtonSize::Small)
            .icon(Icon::Trash)
            .disabled(count == 0)
            .on_click(act(shelf, |shelf, cx| shelf.remove_selection(cx)));
        let close = IconButton::new("offline.select.cancel", Icon::X)
            .size(ButtonSize::Small)
            .title(i18n::tr("downloads:selectCancel"))
            .on_click(act(shelf, |shelf, cx| shelf.set_selecting(false, cx)));
        Some(
            div()
                .absolute()
                .left(page::bleed())
                .right(page::bleed_right())
                .bottom(px(24.0))
                .flex()
                .justify_center()
                .child(
                    glass::surface("offline.selection", GlassSpec::surface().radius(26.0))
                        .plate(px(26.0), Grade::Deep)
                        .shadow(theme::shadow_dropdown())
                        .relative()
                        .children(bench::probe("offline.selection"))
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .py(px(8.0))
                        .pl(px(20.0))
                        .pr(px(8.0))
                        .child(words)
                        .child(all)
                        .children(already)
                        .child(auto_delete(shelf, this.menu, count, tight))
                        .child(remove)
                        .child(close),
                )
                .into_any_element(),
        )
    }
}
