//! « Vous ne voyez pas les bandes-annonces ? » (`TrailerHelpHint.tsx`, REC-3) : au BOUT de la
//! rangée d'actions, une ligne discrète qui mène au guide (`/help/trailers`), et une croix qui la
//! masque pour de bon (préférence du COMPTE `trailerHelp`) — suivie six secondes d'« Annuler » à
//! la même place. La règle (titre sans bande-annonce, serveur mal réglé, rappel pas masqué) est au
//! moteur (`trailerHint`) ; elle n'est posée qu'une fois les bandes-annonces de la fiche connues.
use std::cell::RefCell;
use std::time::Duration;

use gpui::{Context, Div, Task, div, prelude::*, px};
use tentacle_client::FicheView;
use tentacle_gpui_kit::engine::{self, Loadable};
use tentacle_gpui_kit::theme::{self, WEIGHT_MEDIUM, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, icon, route};

use super::MediaPage;
use crate::ask;

/// `TRAILER_HINT_CONFIRM_MS` : « Rappel masqué » reste à sa place, puis s'efface.
const CONFIRM: Duration = Duration::from_millis(6000);

#[derive(Default)]
pub struct HintState {
    /// La fiche dont la règle a été demandée (posée pendant le rendu : une seule demande).
    asked: RefCell<Option<String>>,
    /// La fiche dont le rappel paraît.
    shown: Option<String>,
    /// La fiche dont on confirme le masquage (« Annuler »).
    confirming: Option<String>,
    _confirm: Option<Task<()>>,
}

impl MediaPage {
    fn hide_hint(&mut self, dismissed: bool, cx: &mut Context<Self>) {
        let id = self.item_id.clone();
        if dismissed {
            self.actions.hint.confirming = Some(id.clone());
            self.actions.hint._confirm = Some(cx.spawn(async move |page, cx| {
                cx.background_executor().timer(CONFIRM).await;
                let _ = page.update(cx, |page, cx| {
                    page.actions.hint.confirming = None;
                    cx.notify();
                });
            }));
        } else {
            self.actions.hint.confirming = None;
            self.actions.hint._confirm = None;
        }
        self.actions.hint.shown = (!dismissed).then_some(id);
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |_, _| ask::set_trailer_hint(client, dismissed).await)
            .detach();
    }
}

/// La ligne, ou rien.
pub fn line(page: &MediaPage, view: &FicheView, cx: &mut Context<MediaPage>) -> Option<Div> {
    if super::state::offline(cx) {
        return None;
    }
    let hint = &page.actions.hint;
    // La règle, une fois les bandes-annonces de CETTE fiche connues.
    if let Loadable::Ready(trailers) = page.actions.trailers.state()
        && hint.asked.borrow().as_deref() != Some(view.id.as_str())
    {
        hint.asked.replace(Some(view.id.clone()));
        let (client, id, kind, visible) = (
            engine::client(cx),
            view.id.clone(),
            view.kind.clone(),
            trailers.target.is_some(),
        );
        cx.spawn(async move |page, cx| {
            let show = ask::trailer_hint(client, kind, visible).await;
            let _ = page.update(cx, |page, cx| {
                if page.item_id == id {
                    page.actions.hint.shown = show.then_some(id);
                    cx.notify();
                }
            });
        })
        .detach();
    }
    let p = theme::palette_of(theme::ThemeMode::Dark);
    let row = || {
        div()
            .relative()
            .children(bench::probe("detail.trailer-hint"))
            .flex()
            .items_center()
            .gap(px(4.0))
            .text_size(px(13.0))
            .line_height(px(18.0))
            .font_weight(WEIGHT_MEDIUM)
            .text_color(p.on_media_secondary)
    };
    if hint.confirming.as_deref() == Some(view.id.as_str()) {
        return Some(
            row().gap(px(8.0)).child(i18n::tr("trailerHelp:hintHidden")).child(
                div()
                    .id("detail.trailer-hint.undo")
                    .min_h(px(32.0))
                    .flex()
                    .items_center()
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.on_media_primary)
                    .underline()
                    .cursor_pointer()
                    .on_click(cx.listener(|page, _, _, cx| page.hide_hint(false, cx)))
                    .child(i18n::tr("trailerHelp:hintUndo")),
            ),
        );
    }
    if hint.shown.as_deref() != Some(view.id.as_str()) {
        return None;
    }
    Some(
        row()
            .child(
                div()
                    .id("detail.trailer-hint.link")
                    .min_h(px(32.0))
                    .flex()
                    .items_center()
                    .gap(px(8.0))
                    .cursor_pointer()
                    .hover(move |style| style.text_color(p.on_media_primary))
                    .on_click(|_, _, cx| route::navigate("/help/trailers", cx))
                    .child(icon(Icon::Question, px(15.0), p.on_media_secondary))
                    .child(div().underline().child(i18n::tr("trailerHelp:hintLink"))),
            )
            .child(
                div()
                    .id("detail.trailer-hint.hide")
                    .size(px(32.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .rounded(theme::RADIUS_PILL)
                    .opacity(0.75)
                    .cursor_pointer()
                    .hover(|style| {
                        style.opacity(1.0).bg(gpui::Rgba {
                            r: 1.0,
                            g: 1.0,
                            b: 1.0,
                            a: 0.1,
                        })
                    })
                    .tooltip(tentacle_gpui_kit::components::tip(i18n::tr("trailerHelp:hintHide")))
                    .on_click(cx.listener(|page, _, _, cx| page.hide_hint(true, cx)))
                    .child(icon(Icon::X, px(14.0), p.on_media_secondary)),
            ),
    )
}
