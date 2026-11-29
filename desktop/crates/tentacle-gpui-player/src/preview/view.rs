//! L'ÉLÉMENT de l'aperçu : l'image courante, peinte dans le cadre de son parent (elle le remplit),
//! aux coins demandés. Rien n'est peint tant que la première image de la source en cours n'est pas
//! là — la carte montre l'image du titre dessous, et fond vers la vidéo à `FirstFrame`.

use std::sync::atomic::Ordering;

use gpui::{Context, IntoElement, Render, Styled, Window, canvas};

use super::stage::PreviewPlayer;

impl Render for PreviewPlayer {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let shown = self.owner.as_ref().filter(|owner| owner.showing);
        let frame = shown.and_then(|owner| self.current.clone().map(|image| (image, owner.corners)));
        let painted = self.painted.clone();
        canvas(
            |_, _, _| {},
            move |bounds, _, window, _| {
                if let Some((image, corners)) = frame
                    && window.paint_image(bounds, bounds, corners, image, 0, false).is_ok()
                {
                    painted.fetch_add(1, Ordering::Relaxed);
                }
            },
        )
        .size_full()
    }
}
