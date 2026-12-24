//! L'HABILLAGE d'une case sur la carte d'un titre (`title_card`) : ce que la carte ne sait pas dessiner — une affiche
//! qui reprend ses couleurs, son pourcentage, un bandeau d'état, des logos, une progression, le menu « ⋯ ».
use std::rc::Rc;

use gpui::{IntoElement, WeakEntity, div, prelude::*, px};
use tentacle_client::{ViewAction, ViewGridItem};
use tentacle_gpui_kit::cards::clip::CardClip;
use tentacle_gpui_kit::cards::outside::{Dress, Layer};
use tentacle_gpui_kit::components::{TitleSize, title};
use tentacle_gpui_kit::theme;

use super::card::WHITE;
use super::card_band::band;
use crate::media;
use crate::pane::Pane;

/// Ce que le volet dessine lui-même sur la carte.
pub(super) fn dress(
    pane: WeakEntity<Pane>,
    scope: &str,
    item: &ViewGridItem,
    (share, figure): (Option<f64>, Option<f64>),
    plain: Vec<ViewAction>,
) -> Dress {
    let clip = CardClip::new(theme::RADIUS_LG);
    let picture = share.zip(item.image.clone()).map(|(share, image)| {
        let (pane, scope) = (pane.clone(), scope.to_owned());
        let layer: Layer = Rc::new(move |size, _, cx| {
            let size = (f32::from(size.width), f32::from(size.height));
            let drawn = pane.update(cx, |pane, cx| {
                #[allow(clippy::cast_possible_truncation)]
                let part = share as f32;
                pane.revealed_image(&scope, &image, size, clip, part, cx)
                    .into_any_element()
            });
            drawn.ok()
        });
        layer
    });
    let state = item.band.clone();
    let over: Option<Layer> = (state.is_some() || figure.is_some()).then(|| {
        let layer: Layer = Rc::new(move |size, _, _| {
            let figure = figure.map(|value| {
                let points = (f32::from(size.width) * 0.19).clamp(28.0, 44.0);
                let number = title(crate::parts::percent(value), TitleSize::D2).points(px(points));
                let place = div().absolute().top(px(11.0)).left(px(12.0)).child(number.color(WHITE));
                (super::reveal::figure_shade(clip), place)
            });
            let line = figure.is_none();
            let (shade, number) = figure.unzip();
            let band = state.as_ref().map(|state| band(state, clip, line));
            Some(
                div()
                    .absolute()
                    .inset_0()
                    .children(shade)
                    .children(number)
                    .children(band)
                    .into_any_element(),
            )
        });
        layer
    });
    let (logos, progress) = (item.logos.clone(), item.progress.clone());
    let under = (!logos.is_empty() || progress.is_some()).then(|| {
        let (pane, scope) = (pane.clone(), scope.to_owned());
        let layer: Layer = Rc::new(move |_, _, cx| {
            let logos = media::logos(&scope, &logos, 18.0, 5, cx).map(|row| row.mt(px(3.0)));
            let bar = progress.as_ref().and_then(|progress| {
                let bar = pane.update(cx, |pane, _| pane.progress_bar(progress, false));
                bar.ok().map(|bar| div().mt(px(4.0)).child(bar))
            });
            Some(div().children(logos).children(bar).into_any_element())
        });
        layer
    });
    let more = (!plain.is_empty()).then(|| {
        let (pane, scope) = (pane, scope.to_owned());
        let layer: Layer = Rc::new(move |_, _, cx| {
            let menu = pane.update(cx, |pane, cx| pane.action_menu(&plain, &scope, cx));
            menu.ok().flatten().map(IntoElement::into_any_element)
        });
        layer
    });
    Dress {
        picture,
        over,
        under,
        more,
    }
}
