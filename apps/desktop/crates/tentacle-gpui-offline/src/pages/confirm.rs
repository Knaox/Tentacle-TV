//! LA CONFIRMATION de suppression d'un titre gardé — `DeleteDownloadModal.tsx` : « Supprimer ce
//! téléchargement ? », le titre, ce que la suppression fait du fichier ; « Annuler » / « Supprimer »
//! (danger) au pied, séparé d'un filet. Le moteur retire le fichier (`Remove`).
use gpui::{App, AppContext, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonVariant, modal};
use tentacle_gpui_kit::engine;
use tentacle_gpui_kit::i18n;
use tentacle_gpui_kit::theme::{self, TextScaleExt};

use crate::ask::{self, Gesture};

/// `OfflineSheetFrame width="sm"`.
const WIDTH: f32 = 420.0;

pub fn open(file_id: i64, title: String, cx: &mut App) {
    open_then(file_id, title, None, cx);
}

/// Comme `open`, puis, le titre retiré, `then` (la fiche d'un titre qui n'existe plus ramène au
/// catalogue, comme `OfflineMediaDetail`).
pub fn open_then(file_id: i64, title: String, then: Option<&'static str>, cx: &mut App) {
    // ENTRÉE supprime, Échap annule (la règle des confirmations du kit, I-21).
    modal::open_with_primary(cx, WIDTH, move |_, cx| {
        let confirm = cx.new(|_| Confirm {
            file_id,
            title: title.into(),
            then,
            busy: false,
        });
        let me = confirm.downgrade();
        let primary: modal::Primary = std::rc::Rc::new(move |_, cx| {
            me.update(cx, |confirm, cx| confirm.remove(cx)).ok();
        });
        (confirm.into(), primary)
    });
}

struct Confirm {
    file_id: i64,
    title: SharedString,
    then: Option<&'static str>,
    busy: bool,
}

impl Confirm {
    fn remove(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        cx.notify();
        let (client, file_id, then) = (engine::client(cx), self.file_id, self.then);
        cx.spawn(async move |_, cx| {
            ask::gesture(client, file_id, Gesture::Remove).await;
            cx.update(|cx| {
                modal::close(cx);
                if let Some(path) = then {
                    tentacle_gpui_kit::route::navigate(path, cx);
                }
            });
        })
        .detach();
    }
}

impl Render for Confirm {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        div()
            .flex()
            .flex_col()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .px(px(24.0))
                    .pt(px(24.0))
                    .pb(px(20.0))
                    .child(
                        div()
                            .text_scale(theme::HEADING_3)
                            .child(i18n::tr("downloads:deleteConfirmTitle")),
                    )
                    .child(
                        div()
                            .truncate()
                            .text_size(px(14.0))
                            .font_weight(theme::WEIGHT_SEMIBOLD)
                            .text_color(p.text_secondary)
                            .child(self.title.clone()),
                    )
                    .child(
                        div()
                            .text_size(px(13.0))
                            .line_height(px(21.125))
                            .text_color(p.text_tertiary)
                            .child(i18n::tr("downloads:deleteConfirmMessage")),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .justify_end()
                    .gap(px(8.0))
                    .border_t_1()
                    .border_color(p.border_subtle)
                    .px(px(24.0))
                    .pt(px(16.0))
                    .pb(px(20.0))
                    .child(
                        Button::new("offline.delete.cancel", i18n::tr("common:cancel"))
                            .variant(ButtonVariant::Ghost)
                            .on_click(|_, _, cx| modal::close(cx)),
                    )
                    .child(
                        Button::new("offline.delete.confirm", i18n::tr("downloads:deleteConfirm"))
                            .variant(ButtonVariant::Danger)
                            .disabled(self.busy)
                            .on_click(cx.listener(|confirm, _, _, cx| confirm.remove(cx))),
                    ),
            )
    }
}
