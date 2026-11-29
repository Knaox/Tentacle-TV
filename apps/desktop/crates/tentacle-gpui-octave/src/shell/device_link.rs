//! « Hors ligne » dans le rail — `offline/DeviceNavItem.tsx` : ouvre « Sur cet appareil ». Rien sans la
//! porte du hors ligne (compte de l'appareil, droit `keepOffline`, jamais un profil). Une pastille à la
//! teinte franche sur l'icône tant que des titres partent ; le survol dit « transferts en cours ».

use gpui::{AnyElement, App, SharedString, div, prelude::*, px};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::{components, route, t};

use super::sidebar::{active, nav_link};
use crate::components::fade;
use crate::data::offline;
use crate::paths;
use crate::theme as oc;

pub fn device_link(path: &str, window: &mut gpui::Window, cx: &mut App) -> Option<AnyElement> {
    let kept = offline::kept(cx)?;
    if !kept.visible {
        return None;
    }
    let oc = oc::palette();
    let p = oc.base;
    let current = active(path, paths::DEVICE);
    let id = SharedString::from("octave-nav-device");
    let ink = fade::mix(p.text_secondary, p.text_primary, fade::amount(&id, window, cx));
    let glyph = div()
        .relative()
        .flex_none()
        .child(icon(
            Icon::DownloadSimple,
            px(20.0),
            if current { oc.accent } else { ink },
        ))
        .when(kept.running, |glyph| {
            glyph.child(
                div()
                    .absolute()
                    .top(px(-2.0))
                    .right(px(-2.0))
                    .size_2()
                    .rounded_full()
                    .bg(oc.accent),
            )
        });
    let link = nav_link(id, current, p.text_secondary, window, cx)
        .h_10()
        .px_3()
        .child(glyph)
        .child(t!("music:nav.offline"))
        .when(kept.running, |link| {
            link.tooltip(components::tip(t!("music:nav.offlineBusy")))
        })
        .on_click(|_, _, cx| route::navigate(paths::DEVICE, cx));
    Some(link.into_any_element())
}
