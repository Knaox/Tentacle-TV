//! UNE RECHERCHE VALIDÉE, de son départ à sa dernière page : ce qui est arrivé, ce qui est prêt, ce qui est montré. Rien n'est
//! demandé ici (`read.rs` lit, `mod.rs` dit) : chaque nouvelle entre par un champ, puis `step` rend ce qu'il y a à faire.

use std::collections::{HashMap, HashSet};

use serde_json::Value;

use super::pages::{Art, ArtAsk, Pages, ask_art};
use super::reveal::{Ready, decision, external_art, kind_art, library_art, settle};
use super::shown::{ALL, SearchView, lay_out};
use crate::octave::extension::browse::merge_pages;
use crate::octave::keys::normalize_mbid;

/// Ce qu'il y a à faire après une nouvelle.
#[derive(Default)]
pub(super) struct Step {
    pub art: Vec<ArtAsk>,
    /// Les premiers titres à annoncer à l'extension, une fois.
    pub announce: Vec<String>,
    /// Les vues qui ont changé.
    pub views: Vec<SearchView>,
}

pub(super) const LIBRARY: &str = "library";
pub(super) const EXTERNAL: &str = "external";
/// Les premiers titres d'une extension, préparés dès sa page sûre.
const ANNOUNCED: usize = 3;

pub(super) struct Run {
    pub id: u32,
    pub q: String,
    pub lang: String,
    /// Quand ses sources ont été lues, et l'état de la bibliothèque alors.
    pub read_at: i64,
    pub library_mark: u64,
    pub link: Option<&'static str>,
    pub named: Option<String>,
    /// La réponse de la bibliothèque ; `Null` : elle a refusé.
    pub library: Option<Value>,
    library_art: Art,
    library_shown: Option<Value>,
    pub external: Pages,
    /// Les enregistrements des pages que la bibliothèque a, et ceux qu'on lui a déjà demandés.
    pub known: HashSet<String>,
    pub checked: HashSet<String>,
    announced: bool,
    pub late: bool,
    pub moods: Vec<Value>,
    pub kinds: HashMap<&'static str, Pages>,
    /// Les filtres que l'écran a demandés, et la dernière vue rendue à chacun.
    pub filters: HashMap<&'static str, SearchView>,
}

fn recordings<'a>(tracks: impl Iterator<Item = &'a Value>) -> Vec<String> {
    let mut out = Vec::new();
    for mbid in tracks.filter_map(|track| normalize_mbid(&track["mbids"]["recording"])) {
        if !out.contains(&mbid) {
            out.push(mbid);
        }
    }
    out
}

fn rows<'a>(lists: &'a Value, name: &str) -> impl Iterator<Item = &'a Value> + use<'a> {
    lists[name].as_array().into_iter().flatten()
}

impl Run {
    pub fn new(id: u32, q: &str, lang: &str) -> Self {
        Self {
            id,
            q: q.to_owned(),
            lang: lang.to_owned(),
            read_at: 0,
            library_mark: 0,
            link: None,
            named: None,
            library: None,
            library_art: Art::Unasked,
            library_shown: None,
            external: Pages::default(),
            known: HashSet::new(),
            checked: HashSet::new(),
            announced: false,
            late: false,
            moods: Vec::new(),
            kinds: HashMap::new(),
            filters: HashMap::new(),
        }
    }

    /// Les pages de l'extension bout à bout : ce que la bibliothèque a déjà en est retiré.
    fn merged(&self) -> Value {
        let library = self.library.as_ref().unwrap_or(&Value::Null);
        let mut own = recordings(rows(library, "tracks"));
        own.extend(self.known.iter().cloned());
        let releases: Vec<String> = rows(library, "albums")
            .filter_map(|album| normalize_mbid(&album["mbids"]["release"]))
            .collect();
        merge_pages(&self.external.pages, &own, &releases)
    }

    /// Les enregistrements d'une page dont on ne sait pas encore si la bibliothèque les a ; ils sont notés demandés.
    pub fn unchecked(&mut self, page: &Value) -> Vec<String> {
        let library = self.library.as_ref().unwrap_or(&Value::Null);
        let own = recordings(rows(library, "tracks"));
        let mut asked = recordings(rows(page, "tracks"));
        asked.retain(|mbid| !own.contains(mbid) && self.checked.insert(mbid.clone()));
        asked
    }

    /// Les pochettes d'une section sont là, ou leur temps est passé.
    pub fn art_ready(&mut self, section: &str) {
        let art = match section {
            LIBRARY => Some(&mut self.library_art),
            EXTERNAL => Some(&mut self.external.art),
            kind => self
                .kinds
                .iter_mut()
                .find(|(name, _)| **name == kind)
                .map(|(_, pages)| &mut pages.art),
        };
        if let Some(art) = art.filter(|art| **art == Art::Waiting) {
            *art = Art::Ready;
        }
    }

    /// L'extension sert-elle cette sorte à part ?
    fn served(&self, kind: &str) -> Option<&Pages> {
        self.kinds.get(kind).filter(|pages| pages.available != Some(false))
    }

    pub fn step(&mut self) -> Step {
        let mut step = Step::default();
        if self.link.is_some() {
            step.views = self.changed_views();
            return step;
        }
        let merged = self.merged();
        // Une recherche en échec après une page provisoire : rien de provisoire n'est jamais montré.
        let usable = if self.external.provisional() {
            Value::Null
        } else {
            merged
        };
        if let Some(library) = &self.library {
            ask_art(&mut self.library_art, LIBRARY, || library_art(library), &mut step.art);
        }
        if self.external.ready() {
            ask_art(
                &mut self.external.art,
                EXTERNAL,
                || external_art(&usable),
                &mut step.art,
            );
            if !self.announced && usable.is_object() {
                step.announce = rows(&usable, "tracks")
                    .filter_map(|track| track["external"]["id"].as_str())
                    .take(ANNOUNCED)
                    .map(str::to_owned)
                    .collect();
                self.announced = !step.announce.is_empty();
            }
        }
        self.reveal(usable);
        self.reveal_kinds(&mut step);
        step.views = self.changed_views();
        step
    }

    fn reveal(&mut self, usable: Value) {
        let ready = Ready {
            library: self.library.is_some() && self.library_art == Art::Ready,
            external: self.external.ready() && self.external.art == Art::Ready,
            late: self.late,
        };
        let (library, external) = decision(ready);
        if library || self.library_shown.is_some() {
            let fresh = self.library.as_ref().unwrap_or(&Value::Null);
            // Montrée une fois, la bibliothèque ne fait que se mettre à jour sur place.
            self.library_shown = Some(match &self.library_shown {
                Some(shown) if shown.is_object() => settle(shown, fresh, false),
                _ => fresh.clone(),
            });
        }
        if external && self.external.available == Some(true) {
            self.external.shown = Some(match &self.external.shown {
                Some(shown) if shown.is_object() => settle(shown, &usable, true),
                _ => usable,
            });
        }
    }

    /// Une sorte demandée seule se montre entière, ses pochettes prêtes.
    fn reveal_kinds(&mut self, step: &mut Step) {
        for (kind, pages) in &mut self.kinds {
            if pages.available != Some(true) || !(pages.complete || pages.failed) {
                continue;
            }
            let lists = merge_pages(&pages.pages, &[], &[]);
            ask_art(&mut pages.art, kind, || kind_art(&lists), &mut step.art);
            if pages.art == Art::Ready {
                pages.shown = Some(match &pages.shown {
                    Some(shown) => settle(shown, &lists, true),
                    None => lists,
                });
            }
        }
    }

    /// Ce que ce filtre montre maintenant.
    fn view(&self, filter: &str) -> SearchView {
        let mut view = SearchView {
            run: self.id,
            q: self.q.clone(),
            filter: filter.to_owned(),
            lang: self.lang.clone(),
            link: self.link.map(str::to_owned),
            named: self.named.clone(),
            moods: self.moods.clone(),
            ..SearchView::default()
        };
        let Some(library) = &self.library_shown else {
            return view;
        };
        view.shown = true;
        let external = self.external.shown.as_ref();
        view.external_pending = self.external.available == Some(true) && external.is_none();
        let mut lists = external;
        if filter != ALL {
            if let Some(served) = self.served(filter) {
                lists = served.shown.as_ref();
                view.pending = lists.is_none();
            }
            view.pending |= view.external_pending;
        }
        lay_out(&mut view, library, lists.unwrap_or(&Value::Null));
        // Rien, et plus rien ne viendra : l'extension a fini, ou il n'y en a pas.
        view.empty &= match self.external.available {
            None => false,
            Some(false) => true,
            Some(true) => external.is_some() && (self.external.complete || self.external.failed),
        };
        view
    }

    /// Les vues demandées qui ne disent plus la même chose.
    fn changed_views(&mut self) -> Vec<SearchView> {
        let mut changed = Vec::new();
        let filters: Vec<&'static str> = self.filters.keys().copied().collect();
        for filter in filters {
            let mut now = self.view(filter);
            let last = &self.filters[filter];
            now.revision = last.revision;
            if now != *last {
                now.revision += 1;
                self.filters.insert(filter, now.clone());
                changed.push(now);
            }
        }
        changed
    }

    /// La vue d'un filtre, retenue : ses suites seront dites.
    pub fn asked(&mut self, filter: &'static str) -> SearchView {
        let mut now = self.view(filter);
        now.revision = self.filters.get(filter).map_or(1, |last| last.revision);
        self.filters.insert(filter, now.clone());
        now
    }
}
