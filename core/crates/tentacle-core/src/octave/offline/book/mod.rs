//! LE CARNET DE LA MUSIQUE GARDÉE — ce que ce téléphone garde du compte, tenu en mémoire et DIT aux écrans par petits
//! morceaux : une rangée n'apprend que ce qui la concerne, jamais la liste entière.
//!
//! - ouvert à la première question (`octave.kept › marks`), il se relit quand le moteur hors ligne annonce un changement, et
//!   avance tout seul avec les octets (`watch`) ;
//! - `marks` : l'état de chaque titre gardé et sa pochette sur le disque ; un évènement n'en porte que les changements ;
//! - `button` : « Garder » d'un album, d'une playlist, des titres likés, suivi tant que sa page est ouverte ;
//! - `transfers` : la file des transferts ; `device` : « Sur cet appareil » ; `search` : chercher sans réseau.
//!
//! Un titre qui a CHANGÉ D'IDENTITÉ chez l'extension (`kept_renames`) se trouve aussi sous sa clé d'aujourd'hui.
//! Le bureau n'ouvre pas ce carnet : il garde ses questions à lui (`offlineDevice`, `offlineCollection`).

pub mod button;
pub mod device;
mod lot;
pub mod marks;
pub mod search;
pub mod transfers;
mod watch;

use std::collections::{BTreeMap, HashMap};

use super::kept::{KeptMusicCollection, KeptMusicTrack, kept_transfers_running};
use super::kept_renames::renames_of;
use super::rules::MusicOfflineSurface;
use crate::context::CoreContext;
use crate::door::Event;
use crate::freshness::{Subject, stale::say_changed};
use crate::octave::door::{ExtensionCall, OctaveEvent};
use crate::octave::rows::extension_rows;
use button::{Followed, KeptButtonNews};
use marks::{KeptNews, KeptRowMark};
use transfers::Pace;

#[derive(Default)]
pub struct KeptBook {
    /// Les abonnements sont posés.
    listening: bool,
    /// Ce que l'appareil garde a été lu : avant, on ne sait pas encore.
    loaded: bool,
    pub tracks: Vec<KeptMusicTrack>,
    pub collections: Vec<KeptMusicCollection>,
    /// La clé MONTRÉE aujourd'hui → le rang de sa copie.
    index: HashMap<String, usize>,
    /// La clé d'aujourd'hui → celles d'hier, sous lesquelles une copie a pu être gardée.
    formers: Vec<(String, Vec<String>)>,
    /// Le chemin d'une pochette gardée → son adresse sur l'appareil.
    covers: HashMap<String, String>,
    /// Une copie → l'adresse de sa pochette chez le serveur (lue une fois dans sa fiche).
    addresses: HashMap<i64, String>,
    /// Ce que les écrans savent déjà.
    told: BTreeMap<String, KeptRowMark>,
    holding: Vec<String>,
    /// La portée telle que l'écran l'a lue en dernier (`octave.kept › surface`).
    pub surface: MusicOfflineSurface,
    surface_known: bool,
    followed: Vec<Followed>,
    pace: Pace,
}

impl KeptBook {
    pub fn is_open(&self) -> bool {
        self.listening
    }

    /// La copie gardée de ce titre, sous sa clé d'aujourd'hui ou celle d'hier.
    pub fn copy(&self, key: &str) -> Option<&KeptMusicTrack> {
        self.index.get(key).map(|at| &self.tracks[*at])
    }

    /// Sa copie COMPLÈTE.
    pub fn complete(&self, key: &str) -> bool {
        self.copy(key).is_some_and(|copy| copy.status == "complete")
    }

    pub fn cover_of(&self, copy: &KeptMusicTrack) -> Option<&str> {
        self.covers.get(copy.cover_rel.as_deref()?).map(String::as_str)
    }

    /// Chaque titre sous sa clé ; un titre renommé mène à la copie d'hier, la sienne d'abord.
    fn reindex(&mut self) {
        let live = |at: &usize| self.tracks[*at].status != "canceled";
        let mut index: HashMap<String, usize> = HashMap::new();
        for (at, copy) in self.tracks.iter().enumerate() {
            index.insert(copy.track_key.clone(), at);
        }
        for (shown, formers) in &self.formers {
            if index.get(shown).is_some_and(live) {
                continue;
            }
            let copy = formers
                .iter()
                .filter_map(|former| index.get(former))
                .find(|at| live(at));
            if let Some(at) = copy.copied() {
                index.insert(shown.clone(), at);
            }
        }
        self.index = index;
    }

    /// Tout ce que les écrans doivent savoir maintenant.
    fn marks(&self) -> BTreeMap<String, KeptRowMark> {
        let mark = |(key, at): (&String, &usize)| {
            let copy = &self.tracks[*at];
            let address = self.addresses.get(&copy.file_id).map(String::as_str);
            Some((key.clone(), marks::mark_of(key, copy, self.cover_of(copy), address)?))
        };
        self.index.iter().filter_map(mark).collect()
    }

    fn holding(&self) -> Vec<String> {
        self.collections.iter().map(|one| one.key.clone()).collect()
    }

    fn news(&self, marks: Vec<KeptRowMark>, gone: Vec<String>, holding: Option<Vec<String>>) -> KeptNews {
        KeptNews {
            marks,
            gone,
            holding,
            any: !self.tracks.is_empty(),
            running: kept_transfers_running(&self.tracks),
        }
    }

    /// Ce qui a changé depuis la dernière annonce ; `None` : rien.
    fn step(&mut self) -> Option<KeptNews> {
        let (marks, holding) = (self.marks(), self.holding());
        let changed: Vec<KeptRowMark> = marks
            .iter()
            .filter(|(key, mark)| self.told.get(*key) != Some(mark))
            .map(|(_, mark)| mark.clone())
            .collect();
        let gone: Vec<String> = self
            .told
            .keys()
            .filter(|key| !marks.contains_key(*key))
            .cloned()
            .collect();
        let holding = (holding != self.holding).then_some(holding);
        if changed.is_empty() && gone.is_empty() && holding.is_none() {
            return None;
        }
        self.told = marks;
        if let Some(holding) = &holding {
            self.holding.clone_from(holding);
        }
        Some(self.news(changed, gone, holding))
    }
}

/// Lu sans ouvrir le carnet : personne ne l'a demandé, personne ne s'en sert.
pub fn read<R>(context: &CoreContext, look: impl FnOnce(&KeptBook) -> R) -> R {
    context.read_state(look)
}

/// Le carnet entier, relu ; les écrans apprennent ensuite ce qui change.
pub async fn open(context: &CoreContext) -> KeptNews {
    ready(context).await;
    // Les identités changées depuis qu'un titre a été gardé sont dans les attentes de l'extension.
    let task = context.clone();
    context.tasks.spawn(async move {
        let _ = extension_rows(&task, ExtensionCall::Pending).await;
    });
    context.read_state(|book: &KeptBook| {
        let all = book.told.values().cloned().collect();
        book.news(all, Vec::new(), Some(book.holding.clone()))
    })
}

/// Le pas, et combien de fois, une page attend qu'une lecture déjà en route finisse.
const READING_MS: u64 = 20;
const READING_STEPS: usize = 100;

/// Une page le demande, peut-être avant que les rangées l'aient ouvert (un lien, un lancement hors ligne) : le carnet lu.
pub async fn ready(context: &CoreContext) {
    let loaded = || context.read_state(|book: &KeptBook| book.loaded);
    watch::listen(context);
    if !loaded() {
        watch::reread(context).await;
    }
    for _ in 0..READING_STEPS {
        if loaded() {
            return;
        }
        context.timers.wait(READING_MS).await;
    }
}

/// La portée a-t-elle été lue une fois ?
pub fn surface_known(context: &CoreContext) -> bool {
    context.read_state(|book: &KeptBook| book.surface_known)
}

/// Ce que le compte peut garder ici : les boutons ouverts et la page le suivent.
pub fn take_surface(context: &CoreContext, surface: MusicOfflineSurface) -> MusicOfflineSurface {
    let changed = context.with_state(|book: &mut KeptBook| {
        let changed = book.surface != surface;
        book.surface_known = true;
        book.surface.clone_from(&surface);
        changed
    });
    if changed {
        tell(context);
        say_changed(context, &[Subject::Kept]);
    }
    surface
}

/// Un titre gardé, retiré : le geste rend quand les écrans le savent.
pub async fn settle(context: &CoreContext) {
    if context.read_state(KeptBook::is_open) {
        watch::reread(context).await;
    }
}

/// Dit ce qui a bougé, à qui le montre.
fn tell(context: &CoreContext) {
    let (news, buttons, transfers) = context.with_state(|book: &mut KeptBook| {
        let news = book.step();
        let buttons = book.move_buttons();
        (news, buttons, book.pace.watched())
    });
    if let Some(news) = news {
        context.events.emit(&Event::Octave(OctaveEvent::Kept { news }));
    }
    for news in buttons {
        say_button(context, news);
    }
    if transfers {
        transfers::tell(context);
    }
}

fn say_button(context: &CoreContext, news: KeptButtonNews) {
    context.events.emit(&Event::Octave(OctaveEvent::KeptButton { news }));
}

/// L'extension vient de dire ses attentes : les identités changées depuis hier (`formerIds`).
pub(in crate::octave) fn learn_renames(context: &CoreContext, items: &[serde_json::Value]) {
    if !context.read_state(KeptBook::is_open) {
        return;
    }
    let mut formers: Vec<(String, Vec<String>)> = Vec::new();
    for (former, today) in renames_of(items) {
        match formers.iter_mut().find(|(shown, _)| shown == today.key()) {
            Some((_, known)) => known.push(former),
            None => formers.push((today.key().to_owned(), vec![former])),
        }
    }
    let changed = context.with_state(|book: &mut KeptBook| {
        let changed = book.formers != formers;
        if changed {
            book.formers = formers;
            book.reindex();
        }
        changed
    });
    if changed {
        tell(context);
    }
}
