//! La pochette — `components/Artwork.tsx` : l'image (adresse rendue affichable par le moteur,
//! `data/art.rs`), sinon le repli à SON nom (teinte stable, initiale d'un artiste, note). Le rayon
//! suit les jetons d'Octave (`--oc-radius-art-*`).

use gpui::{App, Corners, Div, ElementId, Pixels, SharedString, div, prelude::*, px, relative, size};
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
    /// La taille de DÉCODAGE, quand elle n'est pas `side` (`decoded_at`).
    decode: Option<Pixels>,
    corners: Corners<Pixels>,
    label: String,
    artist: bool,
    thumb: bool,
    eager: bool,
    /// Posée sur une autre : rien ne la cache tant qu'elle n'est pas là.
    over: bool,
}

impl Artwork {
    pub fn new(id: impl Into<ElementId>, url: Option<&str>, side: Pixels) -> Self {
        Self {
            id: id.into(),
            url: url.filter(|url| !url.is_empty()).map(str::to_owned),
            side,
            decode: None,
            corners: Corners::all(crate::theme::RADIUS_ART_SM),
            label: String::new(),
            artist: false,
            thumb: false,
            eager: false,
            over: false,
        }
    }

    /// Décodée à `side` (la taille de REPOS) quand la pochette s'anime : la taille de décodage est
    /// dans la clé de l'image, une taille nouvelle à chaque image du survol la redemandait — l'aplat
    /// d'attente la remplaçait, elle clignotait (06/12). Comme les cartes du catalogue (`display_size(rest)`).
    pub fn decoded_at(mut self, side: Pixels) -> Self {
        self.decode = Some(side);
        self
    }

    /// La taille à laquelle l'image se décode (et se range au cache).
    fn decode_side(&self) -> Pixels {
        self.decode.unwrap_or(self.side)
    }

    pub fn radius(mut self, radius: Pixels) -> Self {
        self.corners = Corners::all(radius);
        self
    }

    /// Un rayon par coin : une case d'angle de mosaïque (M-21).
    pub fn corners(mut self, corners: Corners<Pixels>) -> Self {
        self.corners = corners;
        self
    }

    /// Ronde : la photo d'un artiste.
    pub fn round(mut self) -> Self {
        self.corners = Corners::all(theme::RADIUS_PILL);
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

    /// Posée sur celle d'avant (`cover_turn`) : pas d'aplat d'attente.
    pub fn over(mut self, over: bool) -> Self {
        self.over = over;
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
            .rounded_tl(self.corners.top_left)
            .rounded_tr(self.corners.top_right)
            .rounded_bl(self.corners.bottom_left)
            .rounded_br(self.corners.bottom_right)
            .overflow_hidden()
            .when(!self.over, |frame| frame.bg(p.fill_soft));
        if let Some(url) = shown {
            let decode = self.decode_side();
            let mut image = ImageBox::new(self.id, Some(url))
                .display_size(size(decode, decode))
                .corners(self.corners)
                .placeholder(if self.over {
                    Placeholder::None
                } else {
                    Placeholder::Color(p.fill_soft)
                });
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

/// Le rayon des coins de la case `index` (0 à 3, en lisant) d'une mosaïque 2 × 2 de rayon `radius` : celui de
/// son coin de la mosaïque, rien ailleurs. PUR, testé.
fn mosaic_corner(index: usize, radius: Pixels) -> Corners<Pixels> {
    let zero = px(0.0);
    let at = |corner: usize| if index == corner { radius } else { zero };
    Corners {
        top_left: at(0),
        top_right: at(1),
        bottom_left: at(2),
        bottom_right: at(3),
    }
}

/// La jaquette d'une playlist — `PlaylistArtwork.tsx` : 2 × 2 à partir de quatre images, sinon la
/// première seule (ou le repli à son nom).
/// `rest` : sa taille de repos, celle du décodage quand `side` s'anime (`Artwork::decoded_at`).
pub fn playlist_artwork(
    id: &str,
    urls: &[String],
    side: Pixels,
    rest: Pixels,
    radius: Pixels,
    label: &str,
    cx: &mut App,
) -> Div {
    if urls.len() < 4 {
        return Artwork::new(
            SharedString::from(format!("{id}-0")),
            urls.first().map(String::as_str),
            side,
        )
        .decoded_at(rest)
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
            // GPUI ne rogne pas un enfant au rayon de son parent : chaque case porte le rayon de SON coin (M-21).
            Artwork::new(SharedString::from(format!("{id}-{index}")), Some(url), half)
                .decoded_at(rest / 2.0)
                .corners(mosaic_corner(index, radius))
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
#[path = "artwork_tests.rs"]
mod tests;
