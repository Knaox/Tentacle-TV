//! L'IMAGE FIXE de la mini-carte — `reportStillReady` de la référence (D-5). La mini-carte peut
//! se montrer au délai sur l'image du titre, avant la première image de la vidéo, quand la source
//! est ouverte (`VideoFragment`) ET que cette image est décodée (`StillReady`) : la vidéo la
//! rejoint en fondu. Tant que la vidéo se prépare, la mini-carte n'est pas dessinée — l'image se
//! charge donc ici, invisible, à la taille FINALE de la scène (celle que la mini-carte demandera),
//! et la machine apprend qu'elle est décodée, une fois par cycle.
use gpui::{AnyElement, Context, Pixels, SharedString, Size, Window, div, prelude::*, px, size};

use tentacle_client::PreviewPhase;

use super::drive::Msg;
use crate::cards::TitleCard;
use crate::images::{self, ImageBox, Placeholder};

impl TitleCard {
    /// L'image fixe de la mini-carte et sa taille de décodage (la scène vidéo à sa place).
    pub(crate) fn still_spec(&self) -> Option<(String, Size<Pixels>)> {
        let placement = self.preview.as_ref()?.placement.as_ref()?;
        let url = self
            .model
            .banner_url
            .clone()
            .or_else(|| self.model.poster_url.clone())?;
        Some((url, size(px(placement.width as f32), px(placement.video_height as f32))))
    }

    /// Pendant que la vidéo se prépare : l'image fixe se charge (invisible) et, décodée, se dit à
    /// la machine. Rien quand aucune vidéo n'est en route.
    pub(crate) fn still_layer(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let video = self.preview.as_ref().is_some_and(|drive| drive.state.phase.video());
        if !video {
            return None;
        }
        let (url, display) = self.still_spec()?;
        let drive = self.preview.as_mut()?;
        let cycle = drive.state.cycle;
        // La machine n'en a besoin que pendant la préparation (`Buffering`) ; la carte, mise en
        // cache, n'est pas redessinée quand l'image arrive : une image de plus tant qu'on attend.
        if drive.state.phase == PreviewPhase::Buffering && drive.still_sent != Some(cycle) {
            if images::decoded(&url, display, false, window, cx) == Some(true) {
                drive.still_sent = Some(cycle);
                super::trace::line(&self.model.key, || "image fixe décodée".to_owned());
                drive.send(Msg::Still);
            } else {
                window.request_animation_frame();
            }
        }
        // Dessinée, la mini-carte porte l'image elle-même ; avant, un porteur invisible la charge
        // (`0.001` et non 0 : une opacité nulle ne peint rien, l'image ne serait pas demandée).
        if self.mini_state().is_some() {
            return None;
        }
        let key = &self.model.key;
        Some(
            div()
                .absolute()
                .top_0()
                .left_0()
                .w(display.width)
                .h(display.height)
                .opacity(0.001)
                .child(
                    ImageBox::new(SharedString::from(format!("mini-backdrop-{key}")), Some(url))
                        .display_size(display)
                        .placeholder(Placeholder::None)
                        .eager(),
                )
                .into_any_element(),
        )
    }
}
