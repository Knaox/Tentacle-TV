//! Le FOND montré d'une bannière — `useLoadedSlide` de la référence (D-16) : la diapositive dont
//! le fond se montre est la dernière dont l'image est DÉCODÉE. L'image en place reste pleine tant
//! que la suivante n'est pas prête (chargée invisible), puis elles s'enchaînent — jamais un fondu
//! vers une image absente, ni une bannière éteinte sur un serveur lent. Une image déjà prête, ou
//! une bannière qui ne montrait rien, prend la place tout de suite ; un échec cède aussi ; au-delà
//! de `SLIDE_WAIT`, on n'attend plus. Le texte et le halo, eux, changent tout de suite (comme la
//! référence, où seul `HeroBackdrop` attend).
use std::time::{Duration, Instant};

use gpui::{Div, Pixels, Size};

use super::layers;
use super::stage::StageSlide;
use super::timing::{self as motion, CROSSFADE, ENTRY_FADE, ROTATE};

/// `SLIDE_WAIT_MS` : le plus long qu'une diapositive attend l'image de la suivante.
const SLIDE_WAIT: Duration = Duration::from_secs(4);

#[derive(Default)]
pub(super) struct BackdropTrack {
    /// Le fond montré, et depuis quand (son travelling et son fondu partent de là).
    shown: Option<(StageSlide, Instant)>,
    /// Le fond quitté, plein dessous le temps du fondu, et où en était son travelling.
    leaving: Option<(StageSlide, f32)>,
    /// La diapositive voulue, et depuis quand elle attend son image.
    wanted: Option<(StageSlide, Instant)>,
    /// Le premier fond de la bannière : son apparition est courte (`ENTRY_FADE`).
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

    /// L'image que la voulue attend (à demander à `images::decoded`) ; `None` : rien n'attend.
    pub(super) fn awaited(&self) -> Option<&str> {
        self.waiting()
            .then(|| self.wanted.as_ref()?.0.image_url.as_deref())
            .flatten()
    }

    /// Prend la voulue dès que son image est décodée ou a échoué (`decoded` : la réponse de
    /// `images::decoded` pour `awaited`), sans image, ou passé `SLIDE_WAIT` ; vrai tant qu'il
    /// reste à attendre ou à fondre (l'horloge de la bannière doit battre).
    pub(super) fn settle(&mut self, decoded: Option<bool>) -> bool {
        if let Some((wanted, since)) = &self.wanted
            && self.waiting()
        {
            let ready = wanted.image_url.is_none() || decoded.is_some() || since.elapsed() >= SLIDE_WAIT;
            if ready {
                self.entry = self.shown.is_none();
                self.leaving = self.shown.take().map(|(old, at)| (old, Self::travel(at)));
                self.shown = Some((wanted.clone(), Instant::now()));
            }
        }
        if self.leaving.is_some() && !self.crossfading() {
            self.leaving = None;
        }
        self.waiting() || self.crossfading() || self.arriving() < 1.0
    }

    /// Un fondu du fond court : il se joue à la cadence de l'écran.
    pub(super) fn animating(&self) -> bool {
        self.crossfading() || self.arriving() < 1.0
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

    fn crossfading(&self) -> bool {
        self.leaving.is_some()
            && self
                .shown
                .as_ref()
                .is_some_and(|(_, since)| since.elapsed() < CROSSFADE + Duration::from_millis(50))
    }

    /// Les calques du fond : le quitté plein, le montré en fondu, la voulue chargée invisible.
    pub(super) fn layers(&self, frame: Size<Pixels>) -> Vec<Div> {
        let mut out = Vec::new();
        if let Some((old, at)) = &self.leaving {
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
        if self.waiting()
            && let Some((wanted, _)) = &self.wanted
        {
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
}

#[cfg(test)]
mod tests {
    use super::*;

    fn slide(key: &str) -> StageSlide {
        StageSlide {
            key: key.to_owned(),
            image_url: Some(format!("http://banc/{key}.jpg")),
            halo_url: None,
        }
    }

    fn shown(track: &BackdropTrack) -> Option<&str> {
        track.shown.as_ref().map(|(slide, _)| slide.key.as_str())
    }

    #[test]
    fn the_shown_backdrop_waits_for_the_next_image() {
        let mut track = BackdropTrack::default();
        // Une bannière qui ne montrait rien prend la première tout de suite.
        track.want(slide("a"));
        assert_eq!(shown(&track), Some("a"));
        // La suivante n'est pas décodée : l'ancienne reste, la voulue se charge invisible.
        track.want(slide("b"));
        assert!(track.settle(None));
        assert_eq!(shown(&track), Some("a"));
        assert_eq!(track.awaited(), Some("http://banc/b.jpg"));
        // Décodée (ou échouée) : elles s'enchaînent, l'ancienne pleine dessous le temps du fondu.
        track.settle(Some(true));
        assert_eq!(shown(&track), Some("b"));
        assert!(track.leaving.is_some());
        track.want(slide("c"));
        track.settle(Some(false));
        assert_eq!(shown(&track), Some("c"));
    }

    #[test]
    fn it_stops_waiting_after_four_seconds() {
        let mut track = BackdropTrack::default();
        track.want(slide("a"));
        track.want(slide("b"));
        if let Some((_, since)) = track.wanted.as_mut() {
            *since -= SLIDE_WAIT;
        }
        track.settle(None);
        assert_eq!(shown(&track), Some("b"));
    }
}
