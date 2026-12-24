//! Les ÉTOILES du survol d'une case — `StarsInput` de la référence (`size="sm"`, `tone="onMedia"`) : cinq
//! étoiles de 16 points, dix demi-crans ; le contour au blanc secondaire des médias, le plein à
//! l'accent de marque (l'ombre portée de la référence, `drop-shadow`, n'existe pas pour un glyphe
//! dans GPUI) ; l'étoile visée grandit de 10 %. Cliquer un demi-cran pose
//! la note (1 à 10) tout de suite, cliquer la note posée la retire — sans feuille. La note du compte
//! se lit au moteur au premier survol, et se garde ici le temps de la séance.
use std::cell::RefCell;
use std::collections::HashMap;

use gpui::{Context, Div, div, prelude::*, px};
use tentacle_gpui_kit::components::{tip, toast};
use tentacle_gpui_kit::theme;
use tentacle_gpui_kit::{Icon, engine, i18n, icon, t};

use crate::ask;
use crate::look;
use crate::pane::Pane;

/// `h-4 w-4`.
const STAR: f32 = 16.0;

thread_local! {
    /// La note du compte par titre (`None` : aucune) ; absent : pas encore lue.
    static SCORES: RefCell<HashMap<String, Option<f64>>> = RefCell::default();
}

/// La note du compte sur ce titre, si elle est connue.
fn known(title: &str) -> Option<Option<f64>> {
    SCORES.with_borrow(|scores| scores.get(title).copied())
}

/// Le demi-cran (1 à 10) d'une note.
fn halves(score: Option<f64>) -> Option<u8> {
    // Entre 1 et 10 : la conversion ne perd rien.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    score
        .map(|score| score.round().clamp(0.0, 10.0) as u8)
        .filter(|half| *half > 0)
}

/// La note du compte sur ce titre, en demi-crans, telle qu'on la connaît.
pub(super) fn score_of(title: &str) -> Option<u8> {
    halves(known(title).flatten())
}

impl Pane {
    /// Un demi-cran choisi : il pose la note, ou la retire si c'est déjà elle.
    pub(super) fn pick_score(&mut self, title: &str, half: u8, cx: &mut Context<Self>) {
        let score = (score_of(title) != Some(half)).then_some(f64::from(half));
        self.rate_card(title.to_owned(), score, cx);
    }

    /// Au survol d'une case qui offre « noter » : sa note se lit une fois, la case se redessine.
    pub(super) fn learn_score(&mut self, title: &str, cx: &mut Context<Self>) {
        if known(title).is_some() {
            return;
        }
        SCORES.with_borrow_mut(|scores| scores.insert(title.to_owned(), None));
        let (client, asked) = (engine::client(cx), title.to_owned());
        cx.spawn(async move |pane, cx| {
            let score = ask::score(&client, asked.clone()).await.ok().flatten();
            SCORES.with_borrow_mut(|scores| scores.insert(asked, score));
            let _ = pane.update(cx, |_, cx| cx.notify());
        })
        .detach();
    }

    fn rate_card(&mut self, title: String, score: Option<f64>, cx: &mut Context<Self>) {
        SCORES.with_borrow_mut(|scores| scores.insert(title.clone(), score));
        cx.notify();
        let client = engine::client(cx);
        cx.spawn(async move |pane, cx| {
            let answer = ask::rate(&client, title.clone(), score).await;
            let _ = pane.update(cx, |pane, cx| match answer {
                Ok(kept) => {
                    SCORES.with_borrow_mut(|scores| scores.insert(title, kept));
                    pane.refresh(cx);
                }
                Err(_) => {
                    SCORES.with_borrow_mut(|scores| scores.remove(&title));
                    toast::failed(cx, t!("extensionViews:callFailed"));
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Les étoiles d'une case (`scope`) pour le titre `title`.
    pub(super) fn card_stars(&mut self, scope: &str, title: &str, cx: &mut Context<Self>) -> Div {
        let aim_key = format!("{scope}/aim");
        let value = halves(known(title).flatten());
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
        let aimed = self.ui.rating.get(&aim_key).map(|half| *half as u8);
        let displayed = aimed.or(value).unwrap_or(0);
        let outline = theme::palette().on_media_secondary;
        let fill = theme::palette().brand_accent;
        let leave_key = aim_key.clone();
        let mut row = div()
            .id(look::id(scope, "stars"))
            .flex()
            .items_center()
            .on_hover(cx.listener(move |pane, hovered: &bool, _, cx| {
                if !*hovered && pane.ui.rating.remove(&leave_key).is_some() {
                    cx.notify();
                }
            }));
        for star in 1..=5_u8 {
            let filled = displayed.saturating_sub((star - 1) * 2).min(2);
            let lifted = aimed.is_some_and(|half| half.div_ceil(2) == star);
            let side = if lifted { STAR * 1.1 } else { STAR };
            let mut cell = div()
                .relative()
                .flex_none()
                .size(px(STAR))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(Icon::Star, px(side), outline));
            if filled > 0 {
                let clip = div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .size(px(STAR))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(icon(Icon::StarFill, px(side), fill));
                // La moitié gauche seule : la boîte coupe l'étoile pleine en son milieu.
                cell = cell.child(if filled == 1 {
                    div()
                        .absolute()
                        .top_0()
                        .left_0()
                        .h(px(STAR))
                        .w(px(STAR / 2.0))
                        .overflow_hidden()
                        .child(clip)
                } else {
                    clip
                });
            }
            for side in 0..2_u8 {
                let half = (star - 1) * 2 + side + 1;
                let current = value == Some(half);
                let key = if current {
                    "reco:removeRatingAria"
                } else {
                    "reco:rateAria"
                };
                let label = i18n::tr_with(key, &[("score", half.to_string())]);
                let (aim, owner) = (format!("{scope}/aim"), title.to_owned());
                let zone = div()
                    .id(look::id(scope, &format!("star-{half}")))
                    .absolute()
                    .top_0()
                    .bottom_0()
                    .w(px(STAR / 2.0))
                    .cursor_pointer()
                    .tooltip(tip(label))
                    .on_hover(cx.listener(move |pane, hovered: &bool, _, cx| {
                        if *hovered {
                            pane.ui.rating.insert(aim.clone(), f64::from(half));
                            cx.notify();
                        }
                    }))
                    .on_click(cx.listener(move |pane, _, _, cx| {
                        cx.stop_propagation();
                        let score = (!current).then_some(f64::from(half));
                        pane.rate_card(owner.clone(), score, cx);
                    }));
                cell = cell.child(if side == 0 { zone.left_0() } else { zone.right_0() });
            }
            row = row.child(cell);
        }
        div().child(row)
    }
}

#[cfg(test)]
mod tests {
    use super::halves;

    #[test]
    fn a_score_lights_its_halves() {
        assert_eq!(halves(None), None);
        assert_eq!(halves(Some(0.0)), None);
        assert_eq!(halves(Some(7.0)), Some(7));
        assert_eq!(halves(Some(10.0)), Some(10));
    }
}
