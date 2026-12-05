//! Le DÉCOR montré d'une bannière — `useLoadedSlide` de la référence (D-16) : la diapositive dont
//! le fond se montre est la dernière dont l'image est DÉCODÉE. L'image en place reste pleine tant
//! que la suivante n'est pas prête (chargée invisible), puis elles s'enchaînent — jamais un fondu
//! vers une image absente, ni une bannière éteinte sur un serveur lent. Une image déjà prête, ou
//! une bannière qui ne montrait rien, prend la place tout de suite ; un échec cède aussi ; au-delà
//! de `SLIDE_WAIT`, on n'attend plus. Le texte, lui, change tout de suite (comme la référence).
//!
//! Le HALO est au pas du fond (G-5) : même diapositive, même fondu, même travelling, et son image
//! floutée est attendue elle aussi. Changé tout de suite (avant), il fondait vers une image pas encore
//! décodée : l'ancien était retiré à la fin du fondu, le nouveau pas là — la lueur s'éteignait d'un
//! coup.
//!
//! Un changement EN PLEIN FONDU (deux tirets, ou une flèche, en moins de 1,25 s) : le décor qui
//! arrivait reste FIGÉ à l'opacité où le changement l'a pris, sur ceux qu'il recouvrait, et le nouveau
//! fond par-dessus le tout ; la pile s'en va quand le nouveau est plein. Avant, l'arrivant passait d'un
//! coup à pleine opacité et ce qu'il recouvrait disparaissait : l'image sautait au clic.
//!
//! L'intensité du halo (0,3 en clair, 0,55 en sombre) est celle de leur CONTENEUR, comme
//! `AmbilightLayer` : le fondu enchaîné se joue DEDANS, puis le tout est atténué. GPUI n'a pas
//! d'opacité de groupe : l'atténuation tombe sur CHAQUE halo, et pendant le fondu l'ancien et le
//! nouveau, chacun à 0,3, couvraient 0,51 — la lueur fonçait de ~30 niveaux en fin de fondu, puis
//! remontait (mesuré). Les halos du dessous prennent donc l'opacité qui redonne le fondu de groupe
//! (`group_opacities`) : elle tombe à 0 avec le fondu, sans saut à leur retrait.
use std::time::{Duration, Instant};

use gpui::{Div, Pixels, Size};

use super::layers;
use super::stage::StageSlide;
use super::timing::{self as motion, CROSSFADE, ENTRY_FADE, ROTATE};

/// `SLIDE_WAIT_MS` : le plus long qu'une diapositive attend l'image de la suivante.
const SLIDE_WAIT: Duration = Duration::from_secs(4);
/// Le fond quitté reste plein sous le fondu, puis s'en va (`CROSSFADE_EXIT` : 50 ms après).
const BACKDROP_EXIT: Duration = Duration::from_millis(1250);
/// Au plus autant de décors quittés sous le montré (des clics en rafale) : au-delà, le plus bas part.
const MAX_LEAVING: usize = 3;

/// Les opacités de calques peints l'un sur l'autre (du dessous au dessus, chacun à `opacities[i]`
/// DANS le groupe) quand leur conteneur atténue CHACUN à `group` : wᵢ / (1 − group·Σⱼ>ᵢ wⱼ), où
/// wᵢ = oᵢ·Πⱼ>ᵢ(1 − oⱼ) est le poids du calque dans le groupe. Peints ainsi, ils valent exactement le
/// groupe atténué de la référence : couverture group·(1 − Π(1 − oᵢ)), couleur group·Σ wᵢ·cᵢ. PUR,
/// essayé.
pub(super) fn group_opacities(opacities: &[f32], group: f32) -> Vec<f32> {
    let mut out = vec![0.0; opacities.len()];
    // Au-dessus du calque : la somme de leurs poids, et ce qu'ils laissent passer.
    let (mut above, mut clear) = (0.0_f32, 1.0_f32);
    for (index, opacity) in opacities.iter().enumerate().rev() {
        let weight = opacity * clear;
        let rest = 1.0 - group * above;
        out[index] = if rest > 1e-6 {
            (weight / rest).clamp(0.0, 1.0)
        } else {
            0.0
        };
        above += weight;
        clear *= 1.0 - opacity;
    }
    out
}

/// Un décor posé : sa diapositive, le départ de son travelling, et son NUMÉRO — l'identité de ses
/// calques (une diapositive quittée puis revenue est deux fois à l'écran).
#[derive(Clone)]
struct Placed {
    slide: StageSlide,
    since: Instant,
    serial: u64,
}

impl Placed {
    fn id(&self) -> String {
        format!("{}~{}", self.slide.key, self.serial)
    }

    /// L'avancée du travelling ; immobile (0) quand les animations se taisent — animations réduites
    /// ou économie d'énergie (M-8).
    fn travel(&self) -> f32 {
        if crate::device::reduced_motion() {
            return 0.0;
        }
        (self.since.elapsed().as_secs_f32() / ROTATE.as_secs_f32()).clamp(0.0, 1.0)
    }
}

#[derive(Default)]
pub(super) struct BackdropTrack {
    /// Le décor montré.
    shown: Option<Placed>,
    /// Les décors quittés, du dessous au dessus, chacun FIGÉ à l'opacité où le changement l'a pris
    /// (plein, hors d'un changement en plein fondu), sous le montré le temps de son fondu. Leur
    /// travelling continue : celui de la référence ne s'arrête pas à la sortie.
    leaving: Vec<(Placed, f32)>,
    /// La diapositive voulue, et depuis quand elle attend ses images.
    wanted: Option<(StageSlide, Instant)>,
    /// Le premier décor de la bannière : son apparition est courte (`ENTRY_FADE`).
    entry: bool,
    /// Le numéro du dernier décor posé.
    serial: u64,
}

impl BackdropTrack {
    /// La diapositive que la bannière veut montrer.
    pub(super) fn want(&mut self, slide: StageSlide) {
        if self.wanted.as_ref().is_some_and(|(wanted, _)| *wanted == slide) {
            return;
        }
        // Une bannière qui ne montrait rien prend la place tout de suite (son entrée est courte).
        if self.shown.is_none() {
            self.entry = true;
            let placed = self.place(slide.clone());
            self.shown = Some(placed);
        }
        // Même titre, autres adresses : on les prend sans fondu.
        if let Some(shown) = self.shown.as_mut()
            && shown.slide.key == slide.key
        {
            shown.slide = slide.clone();
        }
        self.wanted = Some((slide, Instant::now()));
    }

    fn place(&mut self, slide: StageSlide) -> Placed {
        self.serial += 1;
        Placed {
            slide,
            since: Instant::now(),
            serial: self.serial,
        }
    }

    /// La diapositive qui attend ses images (à demander à `images::decoded` : son fond et son halo) ;
    /// `None` : rien n'attend.
    pub(super) fn awaited(&self) -> Option<&StageSlide> {
        self.waiting()
            .then(|| self.wanted.as_ref().map(|(wanted, _)| wanted))
            .flatten()
    }

    /// Prend la voulue dès que son fond ET son halo sont décodés ou ont échoué (`image`, `halo` : la
    /// réponse de `images::decoded` pour chacun), sans image, ou passé `SLIDE_WAIT` ; vrai tant qu'il
    /// reste à attendre ou à fondre (l'horloge de la bannière doit battre).
    pub(super) fn settle(&mut self, image: Option<bool>, halo: Option<bool>) -> bool {
        let ready = self
            .wanted
            .as_ref()
            .filter(|_| self.waiting())
            .and_then(|(wanted, since)| {
                let image_ready = wanted.image_url.is_none() || image.is_some();
                let halo_ready = wanted.halo_url.is_none() || halo.is_some();
                ((image_ready && halo_ready) || since.elapsed() >= SLIDE_WAIT).then(|| wanted.clone())
            });
        if let Some(wanted) = ready {
            self.switch(wanted);
        }
        if !self.crossfading() {
            self.leaving.clear();
        }
        self.waiting() || self.animating()
    }

    /// La voulue prend la place ; le montré passe dessous, figé là où en était son fondu.
    fn switch(&mut self, slide: StageSlide) {
        let reached = self.arriving();
        self.entry = self.shown.is_none();
        if let Some(old) = self.shown.take() {
            // Plein, il cachait déjà tout ce qu'il recouvrait.
            if reached >= 1.0 {
                self.leaving.clear();
            }
            self.leaving.push((old, reached));
            if self.leaving.len() > MAX_LEAVING {
                self.leaving.remove(0);
            }
        }
        let placed = self.place(slide);
        self.shown = Some(placed);
    }

    /// Un fondu court (fond, halo) : il se joue à la cadence de l'écran.
    pub(super) fn animating(&self) -> bool {
        self.arriving() < 1.0 || self.crossfading()
    }

    fn waiting(&self) -> bool {
        match (&self.wanted, &self.shown) {
            (Some((wanted, _)), Some(shown)) => wanted.key != shown.slide.key,
            (Some(_), None) => true,
            _ => false,
        }
    }

    fn arriving(&self) -> f32 {
        self.shown.as_ref().map_or(1.0, |shown| {
            motion::fade(shown.since.elapsed(), if self.entry { ENTRY_FADE } else { CROSSFADE })
        })
    }

    /// Des décors quittés sont encore sous le montré (le fondu enchaîné court).
    fn crossfading(&self) -> bool {
        !self.leaving.is_empty()
            && self
                .shown
                .as_ref()
                .is_some_and(|shown| shown.since.elapsed() < BACKDROP_EXIT)
    }

    /// Les décors à peindre, du dessous au dessus, chacun à son opacité dans le fondu.
    fn stack(&self) -> Vec<(&Placed, f32)> {
        let leaving = self.leaving.iter().filter(|_| self.crossfading());
        let mut out: Vec<(&Placed, f32)> = leaving.map(|(placed, opacity)| (placed, *opacity)).collect();
        out.extend(self.shown.as_ref().map(|shown| (shown, self.arriving())));
        out
    }

    /// Les calques du fond : les quittés, le montré en fondu, la voulue chargée invisible.
    pub(super) fn layers(&self, frame: Size<Pixels>) -> Vec<Div> {
        let mut out: Vec<Div> = self
            .stack()
            .into_iter()
            .map(|(placed, opacity)| {
                let url = placed.slide.image_url.clone();
                layers::backdrop(&placed.id(), url, frame, placed.travel(), opacity)
            })
            .collect();
        // Chargée d'avance, invisible : `0.001` et non 0 (une opacité nulle ne peint rien).
        if let Some(wanted) = self.awaited() {
            out.push(layers::backdrop(
                &wanted.key,
                wanted.image_url.clone(),
                frame,
                0.0,
                0.001,
            ));
        }
        out
    }

    /// Les calques du HALO, au même pas : la pile du fond, aux opacités du fondu de groupe
    /// (`group_opacities`), et celui de la voulue chargé invisible.
    pub(super) fn halos(&self, frame: Size<Pixels>) -> Vec<Div> {
        let stack = self.stack();
        let opacities: Vec<f32> = stack.iter().map(|(_, opacity)| *opacity).collect();
        let painted = group_opacities(&opacities, layers::halo_opacity());
        let mut out: Vec<Div> = stack
            .into_iter()
            .zip(painted)
            .map(|((placed, _), opacity)| {
                let url = placed.slide.halo_url.clone();
                layers::halo(&placed.id(), url, frame, placed.travel(), opacity)
            })
            .collect();
        if let Some(wanted) = self.awaited() {
            out.push(layers::halo(&wanted.key, wanted.halo_url.clone(), frame, 0.0, 0.001));
        }
        out
    }
}

#[cfg(test)]
#[path = "backdrop_tests.rs"]
mod tests;
