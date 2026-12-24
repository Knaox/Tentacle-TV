//! UN TITRE de la « Mue » : la Bricolage étroite des affiches de cinéma, très grande. Un titre de
//! film peut être long de quatre lettres ou de quatre-vingts : celui-ci rapetisse jusqu'à tenir en
//! ses lignes, puis se coupe ; et ses lignes s'équilibrent (`text-wrap: balance`), jamais un mot
//! seul à la dernière.
//!
//! ```ignore
//! title(film.name.clone(), TitleSize::D0).max_width(px(900.0)).lines(2)
//! title(t!("library:films"), TitleSize::D1)          // une ligne, celle de la page
//! ```
//! La taille suit la largeur de la FENÊTRE (les `clamp(…vw…)` de la maquette). Pour un texte qui se
//! compose autrement (une rangée, un bouton), poser l'échelle seule : `.text_scale(theme::title(…))`.
use std::cell::RefCell;
use std::collections::HashMap;

use gpui::{
    App, Font, FontStyle, IntoElement, ParentElement, Pixels, RenderOnce, Rgba, SharedString, Styled, TextRun, Window,
    div, prelude::FluentBuilder, px,
};

use super::title_lines::Words;
use crate::theme::{self, TextScale, TextScaleExt, TitleSize};

/// Un titre rapetisse de tant à chaque essai, et jamais sous cette part de sa taille.
const SHRINK: f32 = 0.93;
const SMALLEST: f32 = 0.42;

/// Un titre à cette échelle.
pub fn title(text: impl Into<SharedString>, size: TitleSize) -> Title {
    Title {
        text: theme::title_text(text),
        size,
        points: None,
        max_width: None,
        lines: 1,
        color: None,
    }
}

#[derive(IntoElement)]
pub struct Title {
    text: SharedString,
    size: TitleSize,
    points: Option<Pixels>,
    max_width: Option<Pixels>,
    lines: usize,
    color: Option<Rgba>,
}

impl Title {
    /// Une taille hors de l'échelle (le nom géant d'une personne) : l'interligne, la graisse et le
    /// rétrécissement restent ceux de l'échelle. À calculer sur la largeur de la FENÊTRE, comme elle.
    pub fn points(mut self, points: Pixels) -> Self {
        self.points = Some(points.round());
        self
    }

    /// La place du titre. Sans elle, il garde sa taille et se coupe à sa boîte.
    pub fn max_width(mut self, width: Pixels) -> Self {
        self.max_width = Some(width);
        self
    }

    /// Ses lignes au plus (une d'office).
    pub fn lines(mut self, lines: usize) -> Self {
        self.lines = lines.max(1);
        self
    }

    pub fn color(mut self, color: Rgba) -> Self {
        self.color = Some(color);
        self
    }
}

/// Un titre mesuré : le texte, la taille demandée, la place, les lignes.
type Key = (SharedString, u32, u32, usize);

/// Ce qui tient : le texte, ses lignes coupées (sinon GPUI coupe), la taille, la largeur.
#[derive(Clone)]
struct Fit {
    text: SharedString,
    cut: bool,
    size: Pixels,
    width: Pixels,
}

thread_local! {
    /// Mesurer un titre coûte quelques dixièmes de milliseconde : une fois suffit.
    static FITS: RefCell<HashMap<Key, Fit>> = RefCell::new(HashMap::new());
}

const KEPT: usize = 128;

/// Mesure un texte dans la police des titres.
struct Ruler<'a> {
    text: &'a SharedString,
    weight: gpui::FontWeight,
    window: &'a Window,
}

/// Une lettre d'une écriture sans espaces entre les mots : thaï, puis tout le bloc chinois, japonais, coréen.
fn breaks_anywhere(letter: char) -> bool {
    matches!(letter, '\u{0E00}'..='\u{0E7F}' | '\u{2E80}'..='\u{FFEF}' | '\u{20000}'..='\u{3FFFF}')
}

impl Ruler<'_> {
    /// Le dessin de la police suit la taille essayée (`theme::title_family`).
    fn width(&self, part: &str, size: Pixels) -> f32 {
        let run = TextRun {
            len: part.len(),
            font: Font {
                family: theme::title_family(size).into(),
                features: Default::default(),
                fallbacks: theme::title_fallbacks(),
                weight: self.weight,
                style: FontStyle::Normal,
            },
            color: gpui::black(),
            background_color: None,
            underline: None,
            strikethrough: None,
        };
        let line = self.window.text_system().layout_line(part, size, &[run], None);
        f32::from(line.width)
    }

    fn words(&self, size: Pixels) -> Words<'_> {
        let words = self.text.split(' ').filter(|word| !word.is_empty());
        Words {
            words: words.map(|word| (word, self.width(word, size))).collect(),
            space: self.width(" ", size),
        }
    }

    /// La plus grande taille où le titre tient, et ses lignes équilibrées ; trop long même à la plus petite, il
    /// finit par « … ».
    fn fit(&self, wanted: Pixels, room: Pixels, lines: usize) -> Fit {
        let (smallest, place) = (wanted * SMALLEST, f32::from(room));
        // Une écriture sans espaces (japonais, thaï) se coupe où elle veut : son « mot » est toute la ligne, à GPUI.
        // Un seul mot latin (« Metropolis ») ne se coupe pas : il rapetisse.
        let spaced = self.text.trim().contains(' ') || !self.text.chars().any(breaks_anywhere);
        let mut size = wanted;
        loop {
            let words = self.words(size);
            let count = if spaced {
                words.rows(place).0.len()
            } else {
                (words.longest() / place).ceil() as usize
            };
            let broken = spaced && words.longest() > place;
            if size <= smallest || (count <= lines && !broken) {
                if !spaced && lines > 1 {
                    let (text, cut) = (self.text.clone(), false);
                    return Fit {
                        text,
                        cut,
                        size,
                        width: room,
                    };
                }
                let within = if count <= lines {
                    words.balanced(place, count)
                } else {
                    place
                };
                let (rows, longest) = words.rows(within);
                // Plusieurs lignes : la boîte les serre. Une seule, ou un « … » au bout : toute la place, où l'appelant
                // l'aligne comme il veut.
                let whole = (2..=lines).contains(&rows.len()) && longest <= place;
                return Fit {
                    text: words.text(&rows, lines, place, |part| self.width(part, size)).into(),
                    cut: true,
                    size,
                    width: if whole { px(longest.ceil()).min(room) } else { room },
                };
            }
            size = (size * SHRINK).max(smallest);
        }
    }
}

impl RenderOnce for Title {
    fn render(self, window: &mut Window, _: &mut App) -> impl IntoElement {
        let scale = theme::title(self.size, window);
        let leading = f32::from(scale.line_height) / f32::from(scale.size);
        let scale = self.points.map_or(scale, |size| TextScale {
            size,
            line_height: size * leading,
            ..scale
        });
        let Some(room) = self.max_width else {
            return body(self.text, scale, self.lines, false, self.color);
        };
        // La mesure vise un pixel de moins : l'arrondi de la mise en page ne coupe pas une ligne pile.
        let key = (
            self.text.clone(),
            f32::from(scale.size).to_bits(),
            f32::from(room).to_bits(),
            self.lines,
        );
        let known = FITS.with_borrow(|fits| fits.get(&key).cloned());
        let fit = known.unwrap_or_else(|| {
            let ruler = Ruler {
                text: &self.text,
                weight: scale.weight.unwrap_or(theme::WEIGHT_EXTRABOLD),
                window,
            };
            let mut fit = ruler.fit(scale.size, room - px(1.0), self.lines);
            fit.width = (fit.width + px(1.0)).min(room);
            FITS.with_borrow_mut(|fits| {
                if fits.len() >= KEPT {
                    fits.clear();
                }
                fits.insert(key, fit.clone());
            });
            fit
        });
        let size = fit.size;
        let scale = TextScale {
            size,
            line_height: size * leading,
            ..scale
        };
        body(fit.text, scale, self.lines, fit.cut, self.color).w(fit.width + size * SIDE * 2.0)
    }
}

/// Ce que l'encre dépasse de sa ligne, en parts du corps : l'interligne d'un titre est plus court que ses
/// lettres. La coupe d'un titre trop long rognerait un « j », une cédille, les points d'un mot arabe.
const SIDE: f32 = 0.05;
const ABOVE: f32 = 0.16;
const BELOW: f32 = 0.3;

/// `cut` : ses lignes sont déjà coupées, GPUI n'a qu'à les poser.
fn body(text: SharedString, scale: TextScale, lines: usize, cut: bool, color: Option<Rgba>) -> gpui::Div {
    let size = scale.size;
    let (side, above, below) = (size * SIDE, size * ABOVE, size * BELOW);
    div()
        // De la place pour l'encre, reprise en marge : le titre occupe la même.
        .px(side)
        .mx(-side)
        .pt(above)
        .mt(-above)
        .pb(below)
        .mb(-below)
        .text_scale(scale)
        .when_some(color, |el, color| el.text_color(color))
        .when(cut, |el| el.whitespace_nowrap())
        .when(!cut && lines == 1, |el| {
            el.whitespace_nowrap().overflow_x_hidden().text_ellipsis()
        })
        .when(!cut && lines > 1, |el| el.line_clamp(lines).text_ellipsis())
        .child(text)
}
