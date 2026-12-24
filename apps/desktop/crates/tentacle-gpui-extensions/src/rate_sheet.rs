//! « NOTER ce titre » (geste d'app `title:rate`) : une petite feuille sur la modale du kit — les
//! étoiles, à la note que le compte a déjà posée (lue au moteur), « Retirer la note » s'il y en a
//! une. Cliquer un demi-cran pose la note (1 à 10) ; la vue derrière se relit.
use std::rc::Rc;

use gpui::{App, AppContext, Context, IntoElement, Render, WeakEntity, Window, div, prelude::*, px};
use tentacle_gpui_kit::components::{Button, ButtonSize, ButtonVariant, modal, toast};
use tentacle_gpui_kit::theme::{self, TextScaleExt, WEIGHT_SEMIBOLD};
use tentacle_gpui_kit::{bench, engine, t};

use crate::ask;
use crate::pane::Pane;
use crate::parts::spinner;
use crate::stars::{lit_halves, stars};

struct RateSheet {
    pane: WeakEntity<Pane>,
    title: String,
    label: String,
    /// La note posée (connue une fois lue), le demi-cran visé, un envoi en vol.
    score: Option<f64>,
    aimed: Option<u8>,
    loaded: bool,
    busy: bool,
}

/// Ouvre la feuille de note du titre ; `label` : les mots du geste (« Noter ce titre »).
pub fn open(pane: WeakEntity<Pane>, title: String, label: String, cx: &mut App) {
    modal::open(cx, 380.0, move |_, cx| {
        cx.new(|cx: &mut Context<RateSheet>| {
            let client = engine::client(cx);
            let asked = title.clone();
            cx.spawn(async move |sheet, cx| {
                let score = ask::score(&client, asked).await.ok().flatten();
                let _ = sheet.update(cx, |sheet, cx| {
                    sheet.score = score;
                    sheet.loaded = true;
                    cx.notify();
                });
            })
            .detach();
            RateSheet {
                pane,
                title,
                label,
                score: None,
                aimed: None,
                loaded: false,
                busy: false,
            }
        })
        .into()
    });
}

impl RateSheet {
    /// Pose la note (ou la retire) : la feuille se ferme sur un geste abouti, la vue se relit.
    fn send(&mut self, score: Option<f64>, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        cx.notify();
        let client = engine::client(cx);
        let (title, pane) = (self.title.clone(), self.pane.clone());
        cx.spawn(async move |sheet, cx| {
            let answer = ask::rate(&client, title, score).await;
            let _ = sheet.update(cx, |sheet, cx| {
                sheet.busy = false;
                match answer {
                    Ok(_) => {
                        modal::close(cx);
                        let _ = pane.update(cx, |pane, cx| pane.refresh(cx));
                    }
                    Err(_) => toast::show(cx, t!("extensionViews:callFailed")),
                }
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for RateSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let p = theme::palette();
        let lit = self
            .aimed
            .unwrap_or_else(|| self.score.map_or(0, |score| lit_halves(score, 10.0)));
        let (aim, pick) = (cx.weak_entity(), cx.weak_entity());
        let row = stars(
            "rate-sheet",
            lit,
            self.loaded && !self.busy,
            Rc::new(move |half, _, cx| {
                let _ = aim.update(cx, |sheet, cx| {
                    if sheet.aimed != half {
                        sheet.aimed = half;
                        cx.notify();
                    }
                });
            }),
            Rc::new(move |half, _, cx| {
                let _ = pick.update(cx, |sheet, cx| sheet.send(Some(f64::from(half)), cx));
            }),
        );
        let mut line = div().flex().items_center().gap(px(12.0)).child(row);
        if self.busy || !self.loaded {
            line = line.child(spinner("rate-sheet-ring", 16.0, p.text_tertiary));
        } else if lit > 0 {
            line = line.child(
                div()
                    .text_size(px(14.0))
                    .font_weight(WEIGHT_SEMIBOLD)
                    .text_color(p.text_primary)
                    .child(t!("extensionViews:rating", value = lit)),
            );
        }
        let mut foot = div().mt(px(8.0)).flex().justify_end().gap(px(8.0));
        if self.score.is_some() {
            foot = foot.child(
                Button::new("rate-sheet-clear", t!("extensionViews:clearRating"))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::Small)
                    .disabled(self.busy)
                    .on_click(cx.listener(|sheet, _, _, cx| sheet.send(None, cx))),
            );
        }
        foot = foot.child(
            Button::new("rate-sheet-close", t!("extensionViews:close"))
                .variant(ButtonVariant::Soft)
                .size(ButtonSize::Small)
                .on_click(|_, _, cx| modal::close(cx)),
        );
        div()
            .w_full()
            .p(px(24.0))
            .flex()
            .flex_col()
            .gap(px(14.0))
            .children(bench::probe("ext.rate"))
            .child(
                div()
                    .text_scale(theme::title_at(theme::TitleSize::D3, px(1440.0)))
                    .text_color(p.text_primary)
                    .child(self.label.clone()),
            )
            .child(line)
            .child(foot)
    }
}
