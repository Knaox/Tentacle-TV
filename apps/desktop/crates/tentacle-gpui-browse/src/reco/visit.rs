//! LA PAGE DE LA VISITE (`useRecoPageVisit`, `RecoNewerPill.tsx`) : la page recalculée en fond ne
//! remplace jamais celle qu'on parcourt — le moteur dit quand l'adopter (`served_page_verdict`) ;
//! sinon elle attend, et si elle apporte du nouveau (`has_new_reco_content`), la pastille
//! « Nouvelles suggestions » la propose (flottante sous la barre, un clic l'affiche et remonte en
//! tête). Ce qu'elle a seulement RETIRÉ sort tout de suite de l'écran (`visibleRecoPage`).
use std::rc::Rc;

use gpui::{Context, Div, div, prelude::*, px};
use tentacle_client::RecoPageView;
use tentacle_client::reco_visit::{ServedPageVerdict, has_new_reco_content, served_page_verdict};
use tentacle_gpui_kit::theme::{self, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{Icon, bench, i18n, icon, page};

use super::RecoPage;

#[derive(Default)]
pub(super) struct Visit {
    /// Partagée : la page et chaque rangée la relisent à chaque rendu, sans recopier ses deux cents titres.
    shown: Option<Rc<RecoPageView>>,
    pending: Option<RecoPageView>,
    /// La première page de la visite a été montrée.
    arrived: bool,
}

/// La page à l'écran, moins les titres que la page servie n'a plus (une rangée vidée part).
fn without_removed(shown: &RecoPageView, served: &RecoPageView) -> RecoPageView {
    let kept = |key: &str| {
        served
            .rows
            .iter()
            .any(|row| row.items.iter().any(|item| item.key == key))
    };
    let mut next = shown.clone();
    for row in &mut next.rows {
        row.items.retain(|item| kept(&item.key));
    }
    next.rows.retain(|row| !row.items.is_empty());
    next
}

impl Visit {
    /// La page à l'écran.
    pub(super) fn current(&self) -> Option<Rc<RecoPageView>> {
        self.shown.clone()
    }

    /// La page à montrer, d'après celle que le moteur sert.
    pub(super) fn show(&mut self, served: &RecoPageView) -> Rc<RecoPageView> {
        match served_page_verdict(self.shown.as_deref(), Some(served), !self.arrived) {
            ServedPageVerdict::Adopt => {
                self.shown = Some(Rc::new(served.clone()));
                self.pending = None;
                self.arrived = true;
            }
            ServedPageVerdict::Hold => {
                let shown = self.shown.clone().unwrap_or_else(|| Rc::new(served.clone()));
                if has_new_reco_content(&shown, served) {
                    self.pending = Some(served.clone());
                } else {
                    self.shown = Some(Rc::new(without_removed(&shown, served)));
                    self.pending = None;
                }
            }
            ServedPageVerdict::Keep => {}
        }
        self.shown.clone().unwrap_or_else(|| Rc::new(served.clone()))
    }
}

impl RecoPage {
    /// La pastille, s'il y a du nouveau qui attend.
    pub(super) fn newer_pill(&self, cx: &mut Context<Self>) -> Option<Div> {
        self.visit.pending.as_ref()?;
        let p = theme::palette();
        Some(
            div()
                .absolute()
                .left(page::bleed())
                .right(page::bleed_right())
                .top(px(14.0))
                .flex()
                .justify_center()
                .child(
                    div()
                        .id("reco.newer")
                        .relative()
                        .children(bench::probe("reco.newer"))
                        .flex()
                        .items_center()
                        .gap(px(8.0))
                        .min_h(px(40.0))
                        .px(px(16.0))
                        .rounded(theme::RADIUS_PILL)
                        .bg(p.surface_3)
                        .hover(move |style| style.bg(p.surface_4))
                        .shadow(theme::shadow_dropdown())
                        .text_size(px(14.0))
                        .font_weight(WEIGHT_SEMIBOLD)
                        .text_color(p.text_primary)
                        .cursor_pointer()
                        .on_click(cx.listener(|reco, _, _, cx| {
                            if let Some(pending) = reco.visit.pending.take() {
                                reco.visit.shown = Some(Rc::new(pending));
                            }
                            reco.scroll.set_offset(gpui::point(px(0.0), px(0.0)));
                            cx.notify();
                        }))
                        .child(icon(Icon::ArrowsClockwise, px(15.0), p.accent))
                        .child(i18n::tr("reco:newerAvailable")),
                ),
        )
    }
}
