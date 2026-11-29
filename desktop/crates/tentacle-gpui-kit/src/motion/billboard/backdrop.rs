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
//! L'intensité du halo (0,3 en clair, 0,55 en sombre) est celle de leur CONTENEUR, comme
//! `AmbilightLayer` : le fondu enchaîné se joue DEDANS, puis le tout est atténué. GPUI n'a pas
//! d'opacité de groupe : l'atténuation tombe sur CHAQUE halo, et pendant le fondu l'ancien et le
//! nouveau, chacun à 0,3, couvraient 0,51 — la lueur fonçait de ~30 niveaux en fin de fondu, puis
//! remontait (mesuré). Le halo quitté prend donc l'opacité qui redonne le fondu de groupe
//! (`halo_under`) : elle tombe à 0 avec le fondu, sans saut à son retrait.
use std::time::{Duration, Instant};

use gpui::{Div, Pixels, Size};

use super::layers;
use super::stage::StageSlide;
use super::timing::{self as motion, CROSSFADE, ENTRY_FADE, ROTATE};

/// `SLIDE_WAIT_MS` : le plus long qu'une diapositive attend l'image de la suivante.
const SLIDE_WAIT: Duration = Duration::from_secs(4);
/// Le fond quitté reste plein sous le fondu, puis s'en va (`CROSSFADE_EXIT` : 50 ms après).
const BACKDROP_EXIT: Duration = Duration::from_millis(1250);

/// L'opacité du halo QUITTÉ sous le nouveau à `p`, quand le conteneur les atténue CHACUN à `group` :
/// (1 − p) / (1 − group·p). Peints l'un sur l'autre, ils valent alors exactement le fondu de la
/// référence (l'ancien plein sous le nouveau, PUIS le tout atténué) : couverture `group`, couleur
/// group·(p·nouveau + (1 − p)·ancien). PUR, essayé.
pub(super) fn halo_under(p: f32, group: f32) -> f32 {
    let rest = 1.0 - group * p;
    if rest > 1e-6 {
        ((1.0 - p) / rest).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

#[derive(Default)]
pub(super) struct BackdropTrack {
    /// Le décor montré, et depuis quand (son travelling et son fondu partent de là).
    shown: Option<(StageSlide, Instant)>,
    /// Le décor quitté, plein dessous le temps du fondu, et où en était son travelling.
    leaving: Option<(StageSlide, f32)>,
    /// La diapositive voulue, et depuis quand elle attend ses images.
    wanted: Option<(StageSlide, Instant)>,
    /// Le premier décor de la bannière : son apparition est courte (`ENTRY_FADE`).
    entry: bool,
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
            self.shown = Some((slide.clone(), Instant::now()));
        }
        // Même titre, autres adresses : on les prend sans fondu.
        if let Some((shown, _)) = self.shown.as_mut()
            && shown.key == slide.key
        {
            *shown = slide.clone();
        }
        self.wanted = Some((slide, Instant::now()));
    }

    fn travel(since: Instant) -> f32 {
        (since.elapsed().as_secs_f32() / ROTATE.as_secs_f32()).clamp(0.0, 1.0)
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
        if let Some((wanted, since)) = &self.wanted
            && self.waiting()
        {
            let image_ready = wanted.image_url.is_none() || image.is_some();
            let halo_ready = wanted.halo_url.is_none() || halo.is_some();
            if (image_ready && halo_ready) || since.elapsed() >= SLIDE_WAIT {
                self.entry = self.shown.is_none();
                self.leaving = self.shown.take().map(|(old, at)| (old, Self::travel(at)));
                self.shown = Some((wanted.clone(), Instant::now()));
            }
        }
        if self.leaving.is_some() && !self.crossfading() {
            self.leaving = None;
        }
        self.waiting() || self.animating()
    }

    /// Un fondu court (fond, halo) : il se joue à la cadence de l'écran.
    pub(super) fn animating(&self) -> bool {
        self.arriving() < 1.0 || self.crossfading()
    }

    fn waiting(&self) -> bool {
        match (&self.wanted, &self.shown) {
            (Some((wanted, _)), Some((shown, _))) => wanted.key != shown.key,
            (Some(_), None) => true,
            _ => false,
        }
    }

    fn arriving(&self) -> f32 {
        self.shown.as_ref().map_or(1.0, |(_, since)| {
            motion::fade(since.elapsed(), if self.entry { ENTRY_FADE } else { CROSSFADE })
        })
    }

    /// Depuis quand le décor montré a pris la place (`None` : aucun décor quitté).
    fn since_switch(&self) -> Option<Duration> {
        self.leaving.as_ref()?;
        self.shown.as_ref().map(|(_, since)| since.elapsed())
    }

    /// Le décor quitté est encore sous le montré (le fondu enchaîné court).
    fn crossfading(&self) -> bool {
        self.since_switch().is_some_and(|elapsed| elapsed < BACKDROP_EXIT)
    }

    /// Les calques du fond : le quitté plein, le montré en fondu, la voulue chargée invisible.
    pub(super) fn layers(&self, frame: Size<Pixels>) -> Vec<Div> {
        let mut out = Vec::new();
        if let Some((old, at)) = &self.leaving
            && self.crossfading()
        {
            out.push(layers::backdrop(&old.key, old.image_url.clone(), frame, *at, 1.0));
        }
        if let Some((slide, since)) = &self.shown {
            out.push(layers::backdrop(
                &slide.key,
                slide.image_url.clone(),
                frame,
                Self::travel(*since),
                self.arriving(),
            ));
        }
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

    /// Les calques du HALO, au même pas : le quitté sous le montré (`halo_under`), le montré en fondu,
    /// celui de la voulue chargé invisible.
    pub(super) fn halos(&self, frame: Size<Pixels>) -> Vec<Div> {
        let mut out = Vec::new();
        if let Some((old, at)) = &self.leaving
            && self.crossfading()
        {
            let under = halo_under(self.arriving(), layers::halo_opacity());
            out.push(layers::halo(&old.key, old.halo_url.clone(), frame, *at, under));
        }
        if let Some((slide, since)) = &self.shown {
            out.push(layers::halo(
                &slide.key,
                slide.halo_url.clone(),
                frame,
                Self::travel(*since),
                self.arriving(),
            ));
        }
        if let Some(wanted) = self.awaited() {
            out.push(layers::halo(&wanted.key, wanted.halo_url.clone(), frame, 0.0, 0.001));
        }
        out
    }
}

#[cfg(test)]
#[path = "backdrop_tests.rs"]
mod tests;
