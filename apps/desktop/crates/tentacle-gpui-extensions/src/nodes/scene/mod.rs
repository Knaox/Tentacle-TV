//! LA SCÈNE d'une page : un `carousel`, ou un `header` à fond d'image, qui l'ouvre. L'image occupe tout le haut et
//! passe sous la colonne ; la tête de la page s'y pose, puis, au pied, le titre géant, ses faits, ses gestes, et les
//! autres diapositives en vignettes. En choisir une change l'image, les mots et les couleurs de toute l'app ; un
//! second clic l'ouvre. Rien ne tourne seul.
//!
//! Ailleurs qu'en tête d'une page (une feuille, un hôte, plus bas dans la vue), le même nœud est une bannière.
mod banner;
mod decor;
mod layout;
mod strip;
mod words;

pub(super) use banner::foot_veil;
pub use decor::Decor;
pub(super) use words::facts_line;

use std::time::Duration;

use gpui::{
    AnyElement, Context, Div, Pixels, Size, Window, div, linear_color_stop, linear_gradient, prelude::*, px, size,
};
use tentacle_client::{ViewAction, ViewBadge, ViewDocument, ViewImage, ViewLogo, ViewNode, ViewSlide};
use tentacle_gpui_kit::paint::scene_veil;
use tentacle_gpui_kit::theme::{self, Scope};
use tentacle_gpui_kit::{bench, motion, page};

use crate::media;
use crate::pane::Pane;
use crate::pane::head::Lead;
use crate::pane::place::framed;

/// Ce qu'une scène montre, tiré d'une diapositive ou d'un en-tête.
pub(super) struct Shown<'a> {
    pub id: &'a str,
    pub eyebrow: Option<&'a str>,
    pub title: &'a str,
    pub logo: Option<&'a ViewImage>,
    pub facts: Vec<&'a str>,
    pub text: Option<&'a str>,
    pub image: Option<&'a ViewImage>,
    pub badges: &'a [ViewBadge],
    pub logos: &'a [ViewLogo],
    pub actions: &'a [ViewAction],
}

impl<'a> Shown<'a> {
    fn of_slide(slide: &'a ViewSlide) -> Self {
        Self {
            id: &slide.id,
            eyebrow: slide.eyebrow.as_deref(),
            title: &slide.title,
            logo: slide.logo.as_ref(),
            facts: slide.subtitle.as_deref().into_iter().collect(),
            text: slide.text.as_deref(),
            image: slide.backdrop.as_ref().or(slide.poster.as_ref()),
            badges: &slide.badges,
            logos: &[],
            actions: &slide.actions,
        }
    }

    /// L'en-tête d'une page, s'il a un fond et n'est pas une carte (un surtitre : le meilleur résultat d'une recherche).
    fn of_header(node: &'a ViewNode) -> Option<Self> {
        let ViewNode::Header {
            eyebrow: None,
            title,
            subtitle,
            backdrop: Some(backdrop),
            meta,
            text,
            badges,
            logos,
            actions,
            logo,
            ..
        } = node
        else {
            return None;
        };
        let facts = subtitle.iter().chain(meta).map(String::as_str).collect();
        Some(Self {
            id: "header",
            eyebrow: None,
            title,
            logo: logo.as_ref(),
            facts,
            text: text.as_deref(),
            image: Some(backdrop),
            badges,
            logos,
            actions,
        })
    }
}

/// La hauteur que la tête prend sur la scène.
const HEAD: f32 = 168.0;
/// Le fondu des mots d'une autre diapositive.
const WORDS: Duration = Duration::from_millis(420);
/// L'ombre qui la porte.
const SHADE: f32 = 300.0;
/// Le titre d'une scène, en parts de celui d'une fiche : la page porte déjà son nom.
const TITLE: f32 = 0.78;

/// La taille de la scène d'une page pas encore ouverte, d'un bord à l'autre de la fenêtre : son image se prépare à elle.
pub(crate) fn coming_size(window: &Window) -> Size<Pixels> {
    let height = layout::height(f32::from(page::height(window)));
    size(window.viewport_size().width, px(height))
}

/// L'ombre du haut : le nom de la page, ses onglets et sa recherche se lisent sur n'importe quelle image.
fn head_shade() -> Div {
    let stop = |alpha: f32, at: f32| linear_color_stop(theme::scrim_media(alpha), at);
    div()
        .absolute()
        .top_0()
        .left_0()
        .right_0()
        .h(px(SHADE))
        .bg(linear_gradient(180.0, stop(0.74, 0.0), stop(0.0, 1.0)))
}

impl Pane {
    /// La scène de cette page, si elle s'ouvre sur une image ; `first` : le premier nœud de son corps.
    pub(crate) fn scene_of(
        &mut self,
        doc: &ViewDocument,
        lead: Option<Lead>,
        first: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let node = doc.body.get(first)?;
        let key = format!("n.{first}");
        let (shown, slides): (Shown<'_>, &[ViewSlide]) = match node {
            ViewNode::Carousel { slides } => {
                let index = self
                    .ui
                    .slide
                    .get(&key)
                    .copied()
                    .unwrap_or(0)
                    .min(slides.len().checked_sub(1)?);
                (Shown::of_slide(&slides[index]), slides.as_slice())
            }
            _ => (Shown::of_header(node)?, &[]),
        };
        let image = shown.image?;
        let url = media::shown_url(image, cx);
        self.feature(Some(image), cx);
        let content = f32::from(self.content_width(doc, window));
        let points = theme::title(theme::TitleSize::D0, window).size * TITLE;
        let at = layout::layout(
            content,
            f32::from(page::height(window)),
            HEAD,
            f32::from(points) * 0.88,
            slides.len(),
        );
        let height = px(at.height);
        self.ui.scene_height = height;
        let full = size(page::bleed() + page::width(window) + page::bleed_right(), height);
        let decor = self
            .ui
            .decor
            .clone()
            .unwrap_or_else(|| cx.new(|_| Decor::new(Default::default())));
        self.ui.decor = Some(decor.clone());
        decor.update(cx, |decor, cx| decor.show(url.as_deref(), full, cx));
        let text = decor.read(cx).text();
        let gutters = self.gutters(cx);
        Some(
            theme::scoped(Scope::Dark, || {
                let mut head = framed(gutters)
                    .absolute()
                    .top(page::TOP)
                    .left_0()
                    .flex()
                    .flex_col()
                    .gap(px(16.0))
                    .child(self.head(doc, lead, true, window, cx));
                if let Some(lead) = lead {
                    head = head.child(self.lead_tabs(doc, lead, window, cx));
                }
                let words = self.scene_words(&shown, &key, &at, points, px(content.min(900.0)), cx);
                // Une autre diapositive : ses mots viennent en fondu, comme son image (la première suit sa page).
                let words = match self.ui.slide.get(&key) {
                    Some(index) => {
                        let id = crate::look::id(&key, &format!("words-{index}"));
                        motion::fade_in(id, words, WORDS).into_any_element()
                    }
                    None => words.into_any_element(),
                };
                let foot = framed(gutters).absolute().left_0().bottom(px(at.foot)).child(
                    div()
                        .relative()
                        .w_full()
                        .child(scene_veil::measure(&text))
                        .child(words)
                        .children(self.scene_strip(&key, slides, &at, cx)),
                );
                div()
                    .relative()
                    .children(bench::probe("ext.scene"))
                    .w(full.width)
                    .h(height)
                    .flex_none()
                    .overflow_hidden()
                    .bg(theme::palette().surface_0)
                    .text_color(theme::palette().text_primary)
                    .child(div().absolute().inset_0().child(decor))
                    .child(head_shade())
                    .child(foot)
                    .child(head)
            })
            .into_any_element(),
        )
    }
}
