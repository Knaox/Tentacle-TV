//! LA ROTATION du bandeau (`useBillboardRotation`, règle du moteur `billboard_activity`).
use std::time::Instant;

use gpui::Context;
use tentacle_gpui_kit::cards::open::turn::watched_since;
use tentacle_gpui_kit::components::modal;
use tentacle_gpui_kit::device;
use tentacle_gpui_kit::motion::billboard::timing::ROTATE;

use super::Scene;

impl Scene {
    /// Peut-elle tourner ? Plusieurs titres, la scène à l'écran, quelqu'un devant, aucune économie, rien
    /// de choisi à la main, et le pointeur ailleurs que sur ce qui se clique.
    fn turns(&self, cx: &mut Context<Self>) -> bool {
        if self.titles.turning.len() < 2 || self.chosen || self.pointed || self.strip_hovered || self.menu.is_some() {
            return false;
        }
        // Sous une fenêtre posée sur la page, ou pendant qu'on regarde une carte, rien ne change dans le dos.
        if modal::is_open(cx) || watched_since(Instant::now(), cx) {
            return false;
        }
        let placement = tentacle_client::BillboardPlacement {
            near: true,
            on_screen: self.on_screen(cx),
            idle: tentacle_client::billboard_idle(self.last_input.elapsed().as_secs_f64() * 1000.0),
            // Le bureau ne mesure pas la qualité du lien : `auto` ne coupe rien, `on` coupe. L'économie
            // d'ÉNERGIE du système (M-8) la fige comme l'économie de données.
            data_saver: tentacle_client::resolve_data_saver(
                device::get(tentacle_client::DATA_SAVER_STORAGE_KEY, cx).as_deref(),
                false,
            ) || device::power_saving(),
        };
        tentacle_client::billboard_activity(placement).rotating
    }

    /// Une minuterie, si elle peut tourner et qu'aucune ne court. Au repos, rien ne bat.
    pub(super) fn arm(&mut self, cx: &mut Context<Self>) {
        if self.turn.is_some() || !self.turns(cx) {
            return;
        }
        let start = Instant::now();
        self.turn = Some(cx.spawn(async move |scene, cx| {
            cx.background_executor().timer(ROTATE).await;
            let _ = scene.update(cx, |scene, cx| {
                scene.turn = None;
                if scene.turns(cx) {
                    // Une carte regardée entre-temps : un temps entier de plus, sans changer de titre.
                    if !watched_since(start, cx) {
                        scene.step(1, cx);
                    }
                    scene.arm(cx);
                }
            });
        }));
    }

    /// Quelqu'un a bougé : la rotation repart, pour un temps entier — jamais un titre qui change à
    /// l'instant où la main revient.
    pub(super) fn wake(&mut self, cx: &mut Context<Self>) {
        self.last_input = Instant::now();
        self.arm(cx);
    }

    pub(super) fn step(&mut self, delta: isize, cx: &mut Context<Self>) {
        let shown = self.shown.clone().unwrap_or_default();
        if let Some(next) = self.titles.turned(&shown, delta).map(|title| title.id.clone()) {
            self.show(&next, cx);
        }
    }
}
