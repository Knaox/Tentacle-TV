//! Le lecteur « En cours » dans un CALQUE DE RACINE du kit (`layers::OVERLAY`) — `NowPlayingSheet` de CEF est
//! `fixed inset-0`, par-dessus TOUT : la page, la barre de défilement de l'app (sa gouttière de 8 points restait
//! visible au bord droit, avec son pouce, quand la feuille vivait dans la page), mais sous les modales et les
//! avis. Le bandeau des feux reste au-dessus d'elle, comme dans la référence.
//!
//! La feuille appartient à la coquille d'Octave : elle n'est montrée que tant qu'Octave est la page, ouverte ou
//! en train de se refermer.

use gpui::{App, Entity, Global, IntoElement, ParentElement, Styled, div};
use tentacle_gpui_kit::{layers, theme};

use super::now_playing_sheet::{self, NowPlayingSheet};
use crate::player::runtime;

#[derive(Default)]
struct Host(Option<Entity<NowPlayingSheet>>);

impl Global for Host {}

/// Le calque (au lancement, une fois).
pub fn install(cx: &mut App) {
    layers::register(cx, layers::OVERLAY, |_, cx| {
        let sheet = cx.try_global::<Host>()?.0.clone()?;
        let open = runtime::existing(cx).is_some_and(|player| player.read(cx).sheet_open);
        (open || now_playing_sheet::leaving()).then(|| {
            div()
                .absolute()
                .top(theme::BAND_HEIGHT)
                .left_0()
                .right_0()
                .bottom_0()
                .child(sheet)
                .into_any_element()
        })
    });
}

/// La coquille d'Octave naît : SA feuille (une seule à la fois) ; elle part avec la coquille.
pub fn host(sheet: &Entity<NowPlayingSheet>, cx: &mut App) {
    cx.set_global(Host(Some(sheet.clone())));
}

/// La coquille d'Octave part : plus de feuille.
pub fn release(sheet_id: gpui::EntityId, cx: &mut App) {
    let host = cx.default_global::<Host>();
    if host.0.as_ref().is_some_and(|sheet| sheet.entity_id() == sheet_id) {
        host.0 = None;
    }
}
