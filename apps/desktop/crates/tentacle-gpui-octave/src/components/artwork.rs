//! La pochette — `components/Artwork.tsx` : l'image (adresse rendue affichable par le moteur,
//! `data/art.rs`), sinon le repli à SON nom (teinte stable, initiale d'un artiste, note). Le rayon
//! suit les jetons d'Octave (`--oc-radius-art-*`).

use gpui::{App, Div, ElementId, Pixels, SharedString, div, prelude::*, px, relative, size};
use tentacle_gpui_kit::icons::{Icon, icon};
use tentacle_gpui_kit::images::{ImageBox, Placeholder};
use tentacle_gpui_kit::theme::{self, FONT_DISPLAY, WEIGHT_BOLD};

use crate::data::art;

/// Une vignette de liste (≤ 64 px) : 128 px demandés au cœur.
const THUMB_ARTWORK_SIZE: u32 = 128;
const FALLBACK_TONES: i64 = 6;

/// La teinte du repli (0 à 5), stable pour un même nom — `fallbackTone`.
fn fallback_tone(seed: &str) -> i64 {
    let hash = seed
        .encode_utf16()
        .fold(0_i32, |hash, unit| hash.wrapping_mul(31).wrapping_add(i32::from(unit)));
    i64::from(hash).abs() % FALLBACK_TONES
}

/// L'initiale d'un artiste ; un article en tête ne fait pas l'initiale d'un groupe — `initialOf`.
fn initial_of(name: &str) -> String {
    let words: Vec<&str> = name.split_whitespace().collect();
    let article = |word: &str| {
        matches!(
            word.to_lowercase().as_str(),
            "the" | "le" | "les" | "la" | "l'" | "a" | "an"
        )
    };
    let meaningful = if words.len() > 1 && article(words[0]) {
        &words[1..]
    } else {
        &words[..]
    };
    meaningful
        .iter()
        .flat_map(|word| word.chars())
        .find(|letter| letter.is_alphanumeric())
        .map(|letter| letter.to_uppercase().collect())
        .unwrap_or_default()
}

/// L'adresse d'une vignette : la taille demandée au cœur, sauf pour un autre hôte ou une taille déjà dite.
pub(crate) fn sized(url: &str, size: u32) -> String {
    let absolute = url.split_once(':').is_some_and(|(scheme, _)| {
        !scheme.is_empty() && scheme.chars().all(|c| c.is_ascii_alphanumeric() || "+.-".contains(c))
    });
    if absolute || url.contains("?size=") || url.contains("&size=") {
        return url.to_owned();
    }
    format!("{url}{}size={size}", if url.contains('?') { '&' } else { '?' })
}

/// L'adresse d'une VIGNETTE de liste (ce que `Artwork::thumb` demande).
pub(crate) fn thumb_address(url: &str) -> String {
    sized(url, THUMB_ARTWORK_SIZE)
}

/// Les adresses qu'une jaquette de playlist ou de mix demande (`playlist_artwork`) : quatre vignettes, sinon
/// la première image en grand.
pub(crate) fn mosaic_addresses(urls: &[String]) -> Vec<String> {
    if urls.len() < 4 {
        return urls.first().cloned().into_iter().collect();
    }
    urls.iter().take(4).map(|url| thumb_address(url)).collect()
}

/// Une pochette carrée de `side` points (ou ronde : un artiste).
pub struct Artwork {
    id: ElementId,
    url: Option<String>,
    side: Pixels,
    radius: Pixels,
    label: String,
    artist: bool,
    thumb: bool,
    eager: bool,
}

impl Artwork {
    pub fn new(id: impl Into<ElementId>, url: Option<&str>, side: Pixels) -> Self {
        Self {
            id: id.into(),
            url: url.filter(|url| !url.is_empty()).map(str::to_owned),
            side,
            radius: crate::theme::RADIUS_ART_SM,
            label: String::new(),
            artist: false,
            thumb: false,
            eager: false,
        }
    }

    pub fn radius(mut self, radius: Pixels) -> Self {
        self.radius = radius;
        self
    }

    /// Ronde : la photo d'un artiste.
    pub fn round(mut self) -> Self {
        self.radius = theme::RADIUS_PILL;
        self
    }

    /// Le repli d'un ARTISTE : son initiale, sinon la silhouette.
    pub fn artist(mut self) -> Self {
        self.artist = true;
        self
    }

    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = label.into();
        self
    }

    pub fn thumb(mut self) -> Self {
        self.thumb = true;
        self
    }

    pub fn eager(mut self) -> Self {
        self.eager = true;
        self
    }

    pub fn render(self, cx: &mut App) -> Div {
        let p = theme::palette();
        let shown = self.url.as_deref().and_then(|url| {
            let url = if self.thumb { thumb_address(url) } else { url.to_owned() };
            art::resolve(&url, cx)
        });
        let frame = div()
            .relative()
            .flex_none()
            .size(self.side)
            .rounded(self.radius)
            .overflow_hidden()
            .bg(p.fill_soft);
        if let Some(url) = shown {
            let mut image = ImageBox::new(self.id, Some(url))
                .display_size(size(self.side, self.side))
                .rounded(self.radius)
                .placeholder(Placeholder::Color(p.fill_soft));
            if self.eager {
                image = image.eager();
            }
            return frame.child(image);
        }
        if self.url.is_some() {
            // L'adresse affichable arrive (une image) : l'aplat d'attente, pas encore le repli.
            return frame;
        }
        let tone = fallback_tone(&self.label);
        let (bg, fg) = match tone {
            1 | 4 => (p.surface_3, p.text_tertiary),
            2 | 5 => (p.surface_4, p.text_secondary),
            _ => (p.surface_2, p.text_tertiary),
        };
        let initial = if self.artist {
            initial_of(&self.label)
        } else {
            String::new()
        };
        let glyph = if initial.is_empty() {
            let which = if self.artist { Icon::User } else { Icon::MusicNotes };
            icon(which, self.side * 0.38, fg).into_any_element()
        } else {
            // `font-size: 40cqw`, police de titre, 700.
            div()
                .font_family(FONT_DISPLAY)
                .font_weight(WEIGHT_BOLD)
                .text_size(self.side * 0.4)
                .line_height(relative(1.0))
                .text_color(fg)
                .child(initial)
                .into_any_element()
        };
        frame.bg(bg).flex().items_center().justify_center().child(glyph)
    }
}

/// La jaquette d'une playlist — `PlaylistArtwork.tsx` : 2 × 2 à partir de quatre images, sinon la
/// première seule (ou le repli à son nom).
pub fn playlist_artwork(id: &str, urls: &[String], side: Pixels, radius: Pixels, label: &str, cx: &mut App) -> Div {
    if urls.len() < 4 {
        return Artwork::new(
            SharedString::from(format!("{id}-0")),
            urls.first().map(String::as_str),
            side,
        )
        .radius(radius)
        .label(label)
        .render(cx);
    }
    let half = side / 2.0;
    let cells: Vec<Div> = urls
        .iter()
        .take(4)
        .enumerate()
        .map(|(index, url)| {
            Artwork::new(SharedString::from(format!("{id}-{index}")), Some(url), half)
                .radius(px(0.0))
                .label(label)
                .thumb()
                .render(cx)
        })
        .collect();
    let mut cells = cells.into_iter();
    let row = |cells: &mut std::vec::IntoIter<Div>| div().flex().children(cells.by_ref().take(2));
    div()
        .flex()
        .flex_col()
        .flex_none()
        .size(side)
        .rounded(radius)
        .overflow_hidden()
        .child(row(&mut cells))
        .child(row(&mut cells))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_teinte_du_repli_est_stable() {
        assert_eq!(fallback_tone("Daft Punk"), fallback_tone("Daft Punk"));
        assert!((0..FALLBACK_TONES).contains(&fallback_tone("x")));
    }

    #[test]
    fn un_article_ne_fait_pas_l_initiale() {
        assert_eq!(initial_of("The Beatles"), "B");
        assert_eq!(initial_of("Indochine"), "I");
    }

    #[test]
    fn une_vignette_demande_sa_taille_au_coeur() {
        assert_eq!(
            sized("/api/music/artwork/a?tag=t", 128),
            "/api/music/artwork/a?tag=t&size=128"
        );
        assert_eq!(sized("https://x.org/a.jpg", 128), "https://x.org/a.jpg");
    }
}
