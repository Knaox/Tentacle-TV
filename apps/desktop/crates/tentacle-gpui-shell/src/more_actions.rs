//! Les GESTES du panneau « Plus » : aller à une adresse (le menu se referme), épingler une
//! bibliothèque ou une liste à la barre (par le moteur). Sortis de `more_panel.rs` (300 lignes).
use gpui::{App, ClickEvent, WeakEntity, Window};
use tentacle_gpui_kit::route;

use crate::top_nav::TopNav;

pub(crate) type Click = Box<dyn Fn(&ClickEvent, &mut Window, &mut App)>;

pub(crate) fn go(nav: &WeakEntity<TopNav>, address: String) -> Click {
    let nav = nav.clone();
    Box::new(move |_, _, cx| {
        nav.update(cx, |nav, cx| nav.close_menu(cx)).ok();
        route::navigate(address.as_str(), cx);
    })
}

pub(crate) fn toggle_pin(nav: &WeakEntity<TopNav>, key: &str, pinned: bool) -> Click {
    let (nav, key) = (nav.clone(), key.to_owned());
    Box::new(move |_, _, cx| {
        nav.update(cx, |nav, cx| nav.pin(key.clone(), !pinned, cx)).ok();
    })
}
