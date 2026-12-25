//! LA FICHE SEMÉE : une feuille s'ouvre dans l'image du clic avec ce que la carte cliquée savait déjà — son affiche,
//! son fond, son titre, son année, sa note, son résumé. La vue de l'extension prend ensuite la suite, au même endroit.
//!
//! La graine se cherche dans la vue MONTRÉE : l'élément dont le geste mène à cette adresse. Rien n'est demandé, rien
//! n'est deviné : ce que l'élément ne dit pas reste une place en attente.
use std::collections::BTreeMap;
use std::rc::Rc;

use tentacle_client::{
    ViewAction, ViewBadge, ViewCalendarEvent, ViewDo, ViewDocument, ViewGridItem, ViewImage, ViewListItem, ViewNode,
    ViewSlide,
};
use tentacle_gpui_kit::cards::outside::title_of;
use tentacle_gpui_kit::i18n;

use crate::pane::ui::MoreState;

/// Ce qu'une feuille montre avant sa vue.
#[derive(Clone, Debug, PartialEq)]
pub struct Seed {
    /// Un document à elle : son en-tête, avec ce que la carte savait.
    pub doc: Rc<ViewDocument>,
    /// Le fond n'est pas connu : son affiche, floutée, en tient lieu.
    pub soft: bool,
    /// « movie:603 » : ce qui permet de trouver son résumé.
    pub subject: Option<String>,
    /// Le geste PRINCIPAL de l'élément y mène : c'est sa fiche.
    pub leads: bool,
    /// L'élément dit où il en est (« Il manque 2 saisons ») : son en-tête aura une phrase de plus.
    pub told: bool,
}

/// L'adresse visée.
struct Target<'a> {
    path: &'a str,
    params: &'a BTreeMap<String, String>,
}

impl Target<'_> {
    fn is(&self, action: &ViewAction) -> bool {
        matches!(&action.action, ViewDo::View { path, params, .. } if path == self.path && params == self.params)
    }

    /// Un de ces gestes y mène ; vrai si c'est l'ouverture de l'élément.
    fn among<'a>(&self, open: Option<&ViewAction>, others: impl IntoIterator<Item = &'a ViewAction>) -> Option<bool> {
        if open.is_some_and(|open| self.is(open)) {
            return Some(true);
        }
        others.into_iter().any(|action| self.is(action)).then_some(false)
    }
}

/// Ce qu'un élément dit de lui, d'où qu'il vienne.
#[derive(Default)]
struct Card<'a> {
    title: &'a str,
    /// « Au cinéma le 16 déc. · 2026 », « Film · 2026 · ★ 6.3 ».
    caption: Option<&'a str>,
    image: Option<&'a ViewImage>,
    backdrop: Option<&'a ViewImage>,
    logo: Option<&'a ViewImage>,
    badges: &'a [ViewBadge],
    rating: Option<f64>,
    subject: Option<&'a str>,
    told: bool,
}

impl<'a> Card<'a> {
    fn of_case(item: &'a ViewGridItem) -> Self {
        Self {
            title: &item.title,
            caption: item.subtitle.as_deref(),
            image: item.image.as_ref(),
            backdrop: item.backdrop.as_ref(),
            rating: item.rating,
            subject: item.subject.as_deref(),
            told: !item.lines.is_empty(),
            ..Self::default()
        }
    }

    fn of_line(item: &'a ViewListItem) -> Self {
        // Son année est dans l'un de ses faits (« Film · 2026 »), parfois dans son sous-titre.
        let mut told = item.meta.iter().chain(&item.subtitle).map(String::as_str);
        Self {
            title: &item.title,
            caption: told.find(|fact| year_in(fact).is_some()),
            image: item.image.as_ref(),
            subject: item.subject.as_deref(),
            ..Self::default()
        }
    }

    fn of_slide(slide: &'a ViewSlide) -> Self {
        Self {
            title: &slide.title,
            caption: slide.subtitle.as_deref(),
            image: slide.poster.as_ref(),
            backdrop: slide.backdrop.as_ref(),
            logo: slide.logo.as_ref(),
            badges: &slide.badges,
            subject: slide.subject.as_deref(),
            ..Self::default()
        }
    }

    fn of_event(event: &'a ViewCalendarEvent) -> Self {
        Self {
            title: &event.title,
            image: event.image.as_ref(),
            backdrop: event.backdrop.as_ref(),
            subject: event.subject.as_deref(),
            ..Self::default()
        }
    }

    /// Ses faits : ce que c'est, son année, sa note.
    fn facts(&self) -> Vec<String> {
        let kind = self.subject.and_then(title_of).map(|title| {
            i18n::tr(if title.is_series() {
                "common:series"
            } else {
                "common:movie"
            })
        });
        let year = self.caption.and_then(year_in);
        let note = self
            .rating
            .filter(|note| *note > 0.0)
            .map(|note| format!("★ {note:.1}"));
        let told = self.caption.and_then(note_in);
        kind.into_iter().chain(year).chain(note.or(told)).collect()
    }

    fn seed(&self, target: &Target<'_>, leads: bool) -> Option<Seed> {
        // Sans image, une fiche n'aurait que son nom : l'attente ordinaire vaut mieux.
        let ground = self.backdrop.or(self.image)?;
        let header = ViewNode::Header {
            eyebrow: None,
            title: self.title.to_owned(),
            subtitle: None,
            image: self.image.cloned(),
            backdrop: Some(ground.clone()),
            meta: self.facts(),
            text: None,
            badges: self.badges.to_vec(),
            logos: Vec::new(),
            subject: self.subject.map(str::to_owned),
            open: None,
            actions: Vec::new(),
            icon: None,
            logo: self.logo.cloned(),
            journey: None,
        };
        Some(Seed {
            doc: Rc::new(ViewDocument {
                contract: 1,
                title: self.title.to_owned(),
                subtitle: None,
                state: target.params.clone(),
                refresh_ms: None,
                toolbar: Vec::new(),
                body: vec![header],
                width: None,
                open: None,
            }),
            soft: self.backdrop.is_none(),
            subject: self.subject.map(str::to_owned),
            leads,
            told: self.told,
        })
    }
}

/// L'année au bout d'une légende (« En streaming · 2008 »). PUR.
fn year_in(caption: &str) -> Option<String> {
    let mut parts = caption.split('·').map(str::trim);
    parts
        .rfind(|part| part.len() == 4 && part.bytes().all(|byte| byte.is_ascii_digit()))
        .map(str::to_owned)
}

/// La note dite par une légende (« Film · 2026 · ★ 6.3 »). PUR.
fn note_in(caption: &str) -> Option<String> {
    let mut parts = caption.split('·').map(str::trim);
    parts.find(|part| part.starts_with('★')).map(str::to_owned)
}

fn in_nodes(nodes: &[ViewNode], target: &Target<'_>) -> Option<Seed> {
    nodes.iter().find_map(|node| match node {
        ViewNode::Section { children, .. } | ViewNode::Columns { children, .. } => in_nodes(children, target),
        ViewNode::Grid { items, .. } => in_cases(items, target),
        ViewNode::List { items, .. } => in_lines(items, target),
        ViewNode::Carousel { slides } => slides.iter().find_map(|slide| {
            let leads = target.among(slide.open.as_ref(), &slide.actions)?;
            Card::of_slide(slide).seed(target, leads)
        }),
        ViewNode::Calendar { events, .. } => events.iter().find_map(|event| {
            let leads = target.among(event.open.as_ref(), [])?;
            Card::of_event(event).seed(target, leads)
        }),
        ViewNode::Steps { items } => items.iter().find_map(|step| in_nodes(&step.children, target)),
        _ => None,
    })
}

fn in_cases(items: &[ViewGridItem], target: &Target<'_>) -> Option<Seed> {
    items.iter().find_map(|item| {
        let leads = target.among(item.open.as_ref(), item.primary.iter().chain(&item.actions))?;
        Card::of_case(item).seed(target, leads)
    })
}

fn in_lines(items: &[ViewListItem], target: &Target<'_>) -> Option<Seed> {
    items.iter().find_map(|item| {
        let Some(leads) = target.among(item.open.as_ref(), item.primary.iter().chain(&item.actions)) else {
            return in_nodes(&item.detail, target);
        };
        Card::of_line(item).seed(target, leads)
    })
}

/// Ce que la vue montrée sait du titre où mène cette adresse ; `more` : les pages suivantes de ses collections.
pub fn find<'a>(
    nodes: &[ViewNode],
    more: impl IntoIterator<Item = &'a MoreState>,
    path: &str,
    params: &BTreeMap<String, String>,
) -> Option<Seed> {
    let target = Target { path, params };
    let mut more = more.into_iter();
    in_nodes(nodes, &target)
        .or_else(|| more.find_map(|more| in_cases(&more.grid, &target).or_else(|| in_lines(&more.list, &target))))
}

/// Les routes où mènent des cases qui ont leur image de fond : ce sont des fiches, elles s'ouvrent sur cette image.
pub fn pictured_routes(nodes: &[ViewNode]) -> Vec<String> {
    let route = |item: &ViewGridItem| match item.open.as_ref().map(|open| &open.action) {
        Some(ViewDo::View { path, .. }) if item.backdrop.is_some() => Some(path.clone()),
        _ => None,
    };
    let found = nodes.iter().flat_map(|node| match node {
        ViewNode::Section { children, .. } | ViewNode::Columns { children, .. } => pictured_routes(children),
        ViewNode::Grid { items, .. } => items.iter().find_map(route).into_iter().collect(),
        _ => Vec::new(),
    });
    found.collect()
}

#[cfg(test)]
#[path = "seed_tests.rs"]
mod tests;
