//! L'AMBIANCE MARINE du lecteur « En cours » — `motion/OceanAmbience.tsx`, `oceanMotion.css` (F-2 : « aucune
//! animation de musique […] ultra sobre ») :
//!
//! - une LUEUR derrière la pochette, à sa teinte (`data/tint.rs`), fixe, renouvelée en fondu à chaque titre ;
//! - des REFLETS : trois flaques de lumière, en haut, qui jouent lentement ;
//! - la HOULE : trois bandes d'eau au pied de la scène, toutes à la teinte de la pochette (celle de devant porte
//!   une crête de lumière), qui dérivent en sens contraires et se soulèvent — plus vite et plus haut quand la
//!   musique s'emballe (`player/energy.rs`).
//!
//! Posée SOUS le contenu, sans pointeur. Coût : des positions et des opacités sur des textures faites une fois,
//! trois tracés ; quinze images par seconde, et seulement si la musique joue — en pause, la mer se fige.

mod paint;
pub mod sea;
mod texture;

use std::sync::Arc;
use std::time::{Duration, Instant};

use gpui::{App, Div, RenderImage, Rgba, Window, div, prelude::*, px, relative};
use tentacle_gpui_kit::theme::{self, ThemeMode};

use crate::player::energy::Drive;
use crate::theme as oc;

/// Le fondu d'entrée de la lueur (`ocOceanFade`, 700 ms).
const GLOW_FADE: Duration = Duration::from_millis(700);

/// Les teintes de la scène pour un thème (`--ocean-*`).
#[derive(Clone, Copy)]
struct Tones {
    glow: f32,
    band_top: f32,
    crest: f32,
    light: f32,
}

fn tones() -> Tones {
    if theme::mode() == ThemeMode::Light {
        Tones {
            glow: 0.16,
            band_top: 0.09,
            crest: 0.7,
            light: 0.45,
        }
    } else {
        Tones {
            glow: 0.2,
            band_top: 0.1,
            crest: 0.14,
            light: 0.07,
        }
    }
}

/// Une texture gardée tant que ce qui la décide (`key`) ne change pas.
struct Kept<K> {
    key: K,
    image: Arc<RenderImage>,
}

#[derive(Default)]
pub struct Ocean {
    clock: sea::Clock,
    /// La lueur de la teinte en cours, et l'instant où elle a paru.
    glow: Option<(Kept<[u8; 3]>, Instant)>,
    /// La lumière des reflets (blanche ; son alpha suit le thème).
    light: Option<Kept<ThemeMode>>,
}

fn bytes(color: Rgba) -> [u8; 3] {
    [color.r, color.g, color.b].map(|value| (value.clamp(0.0, 1.0) * 255.0).round() as u8)
}

impl Ocean {
    /// Rend les textures (la feuille se ferme, ou s'en va).
    pub fn release(&mut self, cx: &mut App) {
        if let Some((kept, _)) = self.glow.take() {
            cx.drop_image(kept.image, None);
        }
        if let Some(kept) = self.light.take() {
            cx.drop_image(kept.image, None);
        }
    }

    fn textures(&mut self, tint: Rgba, tones: Tones, cx: &mut App) {
        let key = bytes(tint);
        let stale = self.glow.as_ref().is_none_or(|(kept, _)| kept.key != key);
        if let Some(image) = stale.then(|| texture::radial(tint, tones.glow)).flatten() {
            let old = self.glow.replace((Kept { key, image }, Instant::now()));
            if let Some((old, _)) = old {
                cx.drop_image(old.image, None);
            }
        }
        let mode = theme::mode();
        let stale = self.light.as_ref().is_none_or(|kept| kept.key != mode);
        if let Some(image) = stale
            .then(|| texture::radial(theme::hex(0xFFFFFF), tones.light))
            .flatten()
        {
            let old = self.light.replace(Kept { key: mode, image });
            if let Some(old) = old {
                cx.drop_image(old.image, None);
            }
        }
    }

    /// La scène, à poser en premier enfant de la feuille. `tint` : la teinte de la pochette (sinon l'accent
    /// d'Octave) ; `running` : la musique joue et la feuille se voit ; `still` : mouvement réduit (la même
    /// composition, fixe).
    pub fn element(
        &mut self,
        tint: Option<Rgba>,
        running: bool,
        still: bool,
        drive: Drive,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let tones = tones();
        let tint = tint.unwrap_or(oc::palette().accent);
        self.textures(tint, tones, cx);
        self.clock.advance(Instant::now(), running && !still, drive);
        let (t, amplitude) = (self.clock.t, self.clock.amplitude);
        let mut scene = div().absolute().inset_0().overflow_hidden();
        // La lueur : `left: -12%`, `top: -10%`, `width: 78%`, `height: 92%` ; en fondu à chaque teinte nouvelle.
        if let Some((kept, since)) = &self.glow {
            let shown = (since.elapsed().as_secs_f32() / GLOW_FADE.as_secs_f32()).min(1.0);
            if shown < 1.0 && !still {
                window.request_animation_frame();
            }
            let opacity = if still { 1.0 } else { (theme::ease_out())(shown) };
            scene = scene.child(
                div()
                    .absolute()
                    .left(relative(-0.12))
                    .top(relative(-0.10))
                    .w(relative(0.78))
                    .h(relative(0.92))
                    .opacity(opacity)
                    .child(paint::stretched(kept.image.clone())),
            );
        }
        if let Some(light) = &self.light {
            for spot in sea::LIGHTS {
                let at = spot.shimmer(t);
                scene = scene.child(
                    div()
                        .absolute()
                        .left(relative(at.left))
                        .top(relative(at.top))
                        .w(relative(at.width))
                        .h(relative(at.height))
                        .opacity(at.opacity)
                        .child(paint::stretched(light.image.clone())),
                );
            }
        }
        for band in sea::BANDS {
            scene = scene.child(
                div()
                    .absolute()
                    .left_0()
                    .right_0()
                    .bottom(px(-sea::SINK - band.bob(t)))
                    .h(relative(band.height))
                    .child(paint::band(
                        band,
                        band.drift(t),
                        amplitude,
                        Rgba {
                            a: tones.band_top,
                            ..tint
                        },
                        theme::hex_alpha(0xFFFFFF, tones.crest),
                    )),
            );
        }
        scene
    }
}
