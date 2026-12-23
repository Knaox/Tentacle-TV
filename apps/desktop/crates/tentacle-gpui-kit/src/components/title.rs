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

/// La taille et la largeur retenues pour un titre : le texte, la taille demandée, la place, les lignes.
type Key = (SharedString, u32, u32, usize);

thread_local! {
    /// Mesurer un titre coûte quelques dixièmes de milliseconde : une fois suffit.
    static FITS: RefCell<HashMap<Key, (Pixels, Pixels)>> = RefCell::new(HashMap::new());
}

const KEPT: usize = 128;

/// Mesure un texte dans la police des titres.
struct Ruler<'a> {
    text: &'a SharedString,
    weight: gpui::FontWeight,
    window: &'a Window,
}

impl Ruler<'_> {
    /// Le dessin de la police suit la taille essayée (`theme::title_family`).
    fn run(&self, len: usize, size: Pixels) -> TextRun {
        TextRun {
            len,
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
        }
    }

    fn width(&self, part: &str, size: Pixels) -> Pixels {
        let run = self.run(part.len(), size);
        self.window.text_system().layout_line(part, size, &[run], None).width
    }

    fn longest_word(&self, size: Pixels) -> Pixels {
        let words = self.text.split_whitespace();
        words.map(|word| self.width(word, size)).fold(px(0.0), Pixels::max)
    }

    fn lines(&self, size: Pixels, width: Pixels) -> usize {
        let run = self.run(self.text.len(), size);
        let shaped = self
            .window
            .text_system()
            .shape_text(self.text.clone(), size, &[run], Some(width), None);
        shaped.map_or(1, |lines| {
            lines.iter().map(|line| line.wrap_boundaries().len() + 1).sum()
        })
    }

    /// La plus grande taille où le titre tient, et la largeur qui équilibre ses lignes.
    fn fit(&self, wanted: Pixels, room: Pixels, lines: usize) -> (Pixels, Pixels) {
        let smallest = wanted * SMALLEST;
        let mut size = wanted;
        // Une écriture sans espaces (japonais) se coupe où elle veut : son « mot » est toute la ligne.
        let broken = |size| self.text.contains(' ') && self.longest_word(size) > room;
        while size > smallest && (self.lines(size, room) > lines || broken(size)) {
            size = (size * SHRINK).max(smallest);
        }
        let count = self.lines(size, room);
        if count < 2 || count > lines {
            return (size, room);
        }
        let mut low = self
            .longest_word(size)
            .max(self.width(self.text, size) / count as f32)
            .min(room);
        let mut high = room;
        while high - low > px(4.0) {
            let middle = (low + high) / 2.0;
            if self.lines(size, middle) <= count {
                high = middle;
            } else {
                low = middle;
            }
        }
        // L'espace qui finit une ligne y tient aussi : sinon elle passe en tête de la suivante, qui se décale.
        (size, (high + self.width(" ", size)).ceil().min(room))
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
            return body(self.text, scale, self.lines, self.color);
        };
        // La mesure vise un pixel de moins : l'arrondi de la mise en page ne coupe pas une ligne pile.
        let key = (
            self.text.clone(),
            f32::from(scale.size).to_bits(),
            f32::from(room).to_bits(),
            self.lines,
        );
        let known = FITS.with_borrow(|fits| fits.get(&key).copied());
        let (size, width) = known.unwrap_or_else(|| {
            let ruler = Ruler {
                text: &self.text,
                weight: scale.weight.unwrap_or(theme::WEIGHT_EXTRABOLD),
                window,
            };
            let (size, width) = ruler.fit(scale.size, room - px(1.0), self.lines);
            let fit = (size, (width + px(1.0)).min(room));
            FITS.with_borrow_mut(|fits| {
                if fits.len() >= KEPT {
                    fits.clear();
                }
                fits.insert(key, fit);
            });
            fit
        });
        let scale = TextScale {
            size,
            line_height: size * leading,
            ..scale
        };
        body(self.text, scale, self.lines, self.color).w(width + size * SIDE * 2.0)
    }
}

/// Ce que l'encre dépasse de sa ligne, en parts du corps : l'interligne d'un titre est plus court que ses
/// lettres. La coupe d'un titre trop long rognerait un « j », une cédille, les points d'un mot arabe.
const SIDE: f32 = 0.05;
const ABOVE: f32 = 0.16;
const BELOW: f32 = 0.3;

fn body(text: SharedString, scale: TextScale, lines: usize, color: Option<Rgba>) -> gpui::Div {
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
        .when(lines == 1, |el| {
            el.whitespace_nowrap().overflow_x_hidden().text_ellipsis()
        })
        .when(lines > 1, |el| el.line_clamp(lines))
        .child(text)
}
