//! CE QUI EST ICI pendant une panne : combien de titres l'appareil garde entiers, et le geste qui y mène.
use gpui::{AnyElement, prelude::*};
use tentacle_client::{OfflineAnswer, OfflineEngineAnswer, OfflineEngineIntent, OfflineIntent, OfflineStatus};

use crate::components::{Button, ButtonSize, ButtonVariant};
use crate::icons::Icon;
use crate::{engine, i18n, route, session};

/// Les titres gardés sur cet appareil, lisibles sans serveur.
const ON_DEVICE: &str = "/on-device";

/// Combien de titres l'appareil garde ENTIERS, lus une fois quand l'écran paraît.
pub(in crate::components) struct Kept(pub Option<usize>);

impl Kept {
    pub fn read(cx: &mut gpui::Context<Self>) -> Self {
        // Le hors ligne appartient au compte de l'appareil : une séance de profil n'en voit rien.
        let allowed = engine::is_installed(cx)
            && session::view(cx).is_some()
            && session::profile_session(cx).is_none()
            && route::knows(ON_DEVICE, cx);
        if allowed {
            let client = engine::client(cx);
            cx.spawn(async move |kept, cx| {
                let intent = OfflineIntent::Engine(Box::new(OfflineEngineIntent::List));
                let Ok(OfflineAnswer::Engine(answer)) = client.ask(intent).await else {
                    return;
                };
                if let OfflineEngineAnswer::List(entries) = *answer {
                    let whole = entries
                        .iter()
                        .filter(|entry| entry.file.status == OfflineStatus::Complete);
                    let count = whole.count();
                    let _ = kept.update(cx, |kept, cx| {
                        kept.0 = Some(count);
                        cx.notify();
                    });
                }
            })
            .detach();
        }
        Self(None)
    }

    /// Ce que la page en dit, et le geste qui y mène ; rien s'il n'y a rien.
    pub fn offer(&self) -> Option<(String, AnyElement)> {
        let count = self.0.filter(|count| *count > 0)?;
        let button = Button::new("trouble.see-here", i18n::tr("mue:trouble.seeHere"))
            .variant(ButtonVariant::Solid)
            .size(ButtonSize::Large)
            .icon(Icon::DownloadSimpleFill)
            .on_click(|_, _, cx| route::navigate(ON_DEVICE, cx));
        Some((
            i18n::tr_with("mue:trouble.here", &[("count", count.to_string())]),
            button.into_any_element(),
        ))
    }
}
