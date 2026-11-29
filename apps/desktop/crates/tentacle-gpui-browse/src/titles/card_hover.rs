//! LE SURVOL d'une carte hors bibliothèque — `ExternalHoverOverlay.tsx` : la coque des cartes
//! (`hover_shell` : le voile, puis le groupe du bas), les étoiles (la note vit sur le TMDB du
//! titre), puis la capsule dans l'ordre que le moteur rend (`ExternalCardOverlay`). Tant que le
//! moteur n'a pas répondu, « Demander » seul (le plateau d'avant).
use std::cell::RefCell;

use gpui::{AnyElement, App, ClickEvent, Window, div, prelude::*};
use tentacle_client::{ExternalCardVariant, MarkKind, TitleRequestOffer};
use tentacle_gpui_kit::cards::external_tray::{ExternalTrayAction, ExternalTrayTitle, external_tray};
use tentacle_gpui_kit::cards::frame::Scale;
use tentacle_gpui_kit::cards::preview::controls;
use tentacle_gpui_kit::cards::stars::{HoverHalf, Pick, hover_stars};
use tentacle_gpui_kit::cards::tray::{Click, TraySize, request_tray};

use super::store;

/// Ce que le survol sait du titre.
pub(super) struct HoverAbout<'a> {
    pub id: &'a str,
    pub title: &'a str,
    pub key: Option<&'a str>,
    pub variant: ExternalCardVariant,
}

/// Le groupe du bas : les étoiles (si le moteur offre la note), puis la capsule.
pub(super) fn hover_group(
    about: HoverAbout<'_>,
    s: Scale,
    request: Option<(&TitleRequestOffer, Click)>,
    dismiss: Option<Click>,
    window: &mut Window,
    cx: &mut App,
) -> Vec<AnyElement> {
    let overlay = store::overlay(about.variant, cx).cloned();
    let (Some(overlay), Some(key)) = (overlay, about.key) else {
        // Le survol du moteur pas encore là (ou un titre sans clé TMDB) : « Demander » seul.
        return request
            .map(|(offer, click)| {
                let label = format!("{} — {}", offer.label, about.title);
                let tray = request_tray(about.id, s, TraySize::Sm, label, click, window, cx);
                zoned(about.id, controls::TRAY, tray.into_any_element())
            })
            .into_iter()
            .collect();
    };
    let mut group = Vec::new();
    if overlay.rate {
        group.push(zoned(about.id, controls::STARS, stars(about.id, key, s, cx)));
    }
    let [watchlist, favorite] = store::marks(key, cx);
    let label = request.as_ref().map(|(offer, _)| offer.label.clone());
    let tray_title = ExternalTrayTitle {
        size: TraySize::Sm,
        title: about.title,
        request: label.as_deref(),
        watchlist,
        favorite,
    };
    // `on` est appelé une fois par bouton, dans l'ordre : chaque geste unique se prend une fois.
    let request = RefCell::new(request.map(|(_, click)| click));
    let dismiss = RefCell::new(dismiss);
    let owned = key.to_owned();
    let mark = move |kind: MarkKind| -> Click {
        let key = owned.clone();
        Box::new(move |_: &ClickEvent, _: &mut Window, cx: &mut App| {
            cx.stop_propagation();
            store::toggle(&key, kind, cx);
        })
    };
    let tray = external_tray(
        about.id,
        s,
        tray_title,
        &overlay,
        |action| match action {
            ExternalTrayAction::Request => request.borrow_mut().take(),
            ExternalTrayAction::Watchlist => Some(mark(MarkKind::Watchlist)),
            ExternalTrayAction::Favorite => Some(mark(MarkKind::Like)),
            ExternalTrayAction::Dismiss => dismiss.borrow_mut().take(),
            // « Plus d'infos » (sous un aperçu) : le clic de la carte ouvre déjà la page du titre.
            ExternalTrayAction::Details => None,
        },
        window,
        cx,
    );
    group.push(zoned(about.id, controls::TRAY, tray.into_any_element()));
    group
}

/// Une commande du survol relève sa zone sous l'identité de la carte (H-3, `controls`) : un pointeur
/// posé dessus, ou entre deux de ses boutons, ne lance jamais l'aperçu (la mini-carte, `.controls(id)`).
fn zoned(id: &str, slot: usize, control: AnyElement) -> AnyElement {
    div()
        .relative()
        .child(control)
        .child(controls::control_zone(id, slot))
        .into_any_element()
}

/// Les cinq étoiles d'un titre absent : survoler un demi-cran montre la note qu'il poserait,
/// cliquer la pose (le cran posé la retire).
fn stars(id: &str, key: &str, s: Scale, cx: &App) -> AnyElement {
    let value = store::score(key, cx);
    let hovered = store::star_hover(key, cx);
    let hover = |score: u8| -> HoverHalf {
        let key = key.to_owned();
        Box::new(move |hovered: &bool, window: &mut Window, cx: &mut App| {
            let hovered = *hovered;
            let current = cx.default_global::<store::TitleStore>();
            // Quitter un cran n'efface que SON survol (le suivant a déjà pris la main).
            if hovered {
                current.star_hover = Some((key.clone(), score));
            } else if current.star_hover.as_ref() == Some(&(key.clone(), score)) {
                current.star_hover = None;
            }
            window.refresh();
        })
    };
    let pick = |score: u8| -> Pick {
        let key = key.to_owned();
        Box::new(move |_: &ClickEvent, _: &mut Window, cx: &mut App| store::rate(&key, score, cx))
    };
    hover_stars(id, s, 16.0, value, hovered, hover, pick).into_any_element()
}
