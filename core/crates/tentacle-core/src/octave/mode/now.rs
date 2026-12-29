//! OCTAVE EST-IL LÀ, MAINTENANT ? (`octave.modeNow`) — ce que le serveur déclare, ce que ce compte y a, le hors ligne et la
//! photographie du dernier lancement (`tentacle_octave_launch`), réunis par les règles de `stay`. Le moteur suit ses
//! propres nouvelles (configuration, réseau, droits, bibliothèque, séance) et dit chaque changement par
//! `octave.modeChanged` : la porte d'Octave et la bascule de l'en-tête n'ont plus rien à calculer.
//!
//! Avant lui, à l'ouverture, l'app lit la photographie elle-même, sans attendre ; c'est lui qui la tient. Une PANNE n'y entre
//! jamais.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use ts_rs::TS;

use super::OCTAVE_LAUNCH_MIRROR_KEY;
use super::launch::{OctaveLaunchMirror, parse_octave_launch_mirror};
use super::startup::OctaveAvailabilityState;
use super::stay::{OctaveModeFacts, octave_mirror_note, octave_stay_verdict, octave_switch_shown};
use crate::connectivity::{ConnectivityEvent, offline_now};
use crate::context::CoreContext;
use crate::door::Event;
use crate::freshness::{FreshnessEvent, Subject};
use crate::octave::OctaveEvent;
use crate::octave::net::{self, MusicCall};
use crate::session::launch_mirror::owner as owner_name;
use crate::session::{SessionEvent, SessionMode};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize, TS)]
#[serde(rename_all = "camelCase")]
#[ts(export, export_to = "octave/", rename = "OctaveModeNow")]
pub struct ModeNow {
    /// La porte d'une page d'Octave : « open », « wait » (on ne sait pas encore) ou « leave ».
    #[serde(deserialize_with = "crate::wire::fixed")]
    pub verdict: crate::wire::FixedStr,
    /// La bascule des films vers Octave se montre.
    pub switch_shown: bool,
    /// Ce compte a Octave ici : le serveur le dit, ou, hors ligne, il l'avait dit.
    pub available: bool,
}

/// Ce que le serveur a dit de la musique de CE compte.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Status {
    Told(bool),
    /// Il n'a pas répondu, et n'avait encore rien dit.
    Failed,
}

#[derive(Default)]
struct ModeBook {
    status: Option<(String, Status)>,
    reading: bool,
    following: bool,
    /// Une page d'Octave est ouverte, ou l'a été : la photographie se tient à jour.
    entered: bool,
    told: Option<ModeNow>,
}

fn owner(context: &CoreContext) -> Option<String> {
    let view = context.session.current()?.view();
    Some(owner_name(&view.server_url, &view.user_id))
}

/// Le serveur Tentacle de la séance déclare-t-il la musique ? (en direct, les pages d'Octave n'existent pas)
fn declared(context: &CoreContext) -> bool {
    context.session.mode() == Some(SessionMode::Server) && context.capabilities.server_has("music.library")
}

/// Les faits, tels qu'on les connaît à l'instant : aucun réseau.
fn facts(context: &CoreContext, owner: Option<&str>, mirror_available: bool) -> OctaveModeFacts {
    let status = context.read_state(|book: &ModeBook| {
        let known = book.status.as_ref().filter(|(whose, _)| Some(whose.as_str()) == owner);
        known.map(|(_, status)| status.clone())
    });
    let capabilities = &context.capabilities;
    let direct = context.session.mode() == Some(SessionMode::Direct);
    let (available, settled) = if owner.is_none() || direct {
        (false, true)
    } else if declared(context) {
        (status == Some(Status::Told(true)), status.is_some())
    } else {
        (false, capabilities.settled())
    };
    OctaveModeFacts {
        fresh: OctaveAvailabilityState { available, settled },
        failed: status == Some(Status::Failed),
        config_known: direct || capabilities.known(),
        offline: offline_now(context),
        mirror_available,
    }
}

/// Relit tout ce qu'on sait, tient la photographie, et rend ce qui en découle.
async fn look(context: &CoreContext) -> ModeNow {
    let owner = owner(context);
    let store = &context.services.store;
    let raw = store.get(OCTAVE_LAUNCH_MIRROR_KEY).await.ok().flatten();
    let mirror = parse_octave_launch_mirror(raw.as_deref());
    let mirrored = mirror
        .as_ref()
        .is_some_and(|mirror| Some(&mirror.owner) == owner.as_ref() && mirror.available);
    let facts = facts(context, owner.as_deref(), mirrored);
    let entered = context.read_state(|book: &ModeBook| book.entered);
    if let (true, Some(owner), Some(available)) = (entered, owner, octave_mirror_note(&facts)) {
        let next = OctaveLaunchMirror { owner, available };
        if mirror.as_ref() != Some(&next) {
            // Un stockage plein ou refusé : le prochain lancement s'ouvrira sur les films, rien de plus.
            let _ = store.set_json(OCTAVE_LAUNCH_MIRROR_KEY, &next).await;
        }
    }
    // Entre la configuration du serveur et le mot de la musique : ce que ce compte voyait la dernière fois, pas un trou.
    let remembered = mirrored && (facts.offline || !facts.fresh.settled);
    ModeNow {
        verdict: octave_stay_verdict(&facts),
        switch_shown: octave_switch_shown(&facts) || remembered,
        available: facts.fresh.available || remembered,
    }
}

async fn tell(context: &CoreContext) {
    let view = look(context).await;
    let news = context.with_state(|book: &mut ModeBook| book.told.replace(view.clone()).as_ref() != Some(&view));
    if news {
        context.events.emit(&Event::Octave(OctaveEvent::ModeChanged { view }));
    }
}

/// Le compte a-t-il de la musique, et le droit d'y entrer ? Une panne ne remplace jamais ce qu'il avait dit.
async fn read_status(context: &CoreContext) {
    let Some(owner) = owner(context).filter(|_| declared(context) && !offline_now(context)) else {
        return;
    };
    if context.with_state(|book: &mut ModeBook| std::mem::replace(&mut book.reading, true)) {
        return;
    }
    let answer = net::run(context, MusicCall::Status).await;
    context.with_state(|book: &mut ModeBook| {
        book.reading = false;
        let known = book.status.as_ref().is_some_and(|(whose, _)| *whose == owner);
        match answer {
            Ok(status) => {
                let available = status["available"] == true && status["octaveAccess"] != Value::Bool(false);
                book.status = Some((owner, Status::Told(available)));
            }
            Err(_) if known => {}
            Err(_) => book.status = Some((owner, Status::Failed)),
        }
    });
}

/// Ce qu'on sait maintenant, puis ce que le serveur en dit.
fn refresh(context: &CoreContext) {
    let task = context.clone();
    context.tasks.spawn(async move {
        tell(&task).await;
        read_status(&task).await;
        tell(&task).await;
    });
}

/// Cette nouvelle peut-elle changer la réponse ?
fn concerns(event: &Event) -> bool {
    match event {
        Event::Capabilities(_) | Event::Session(SessionEvent::Changed { .. }) => true,
        Event::Connectivity(ConnectivityEvent::Changed { .. }) => true,
        Event::Freshness(FreshnessEvent::Rights | FreshnessEvent::Everything { .. }) => true,
        Event::Freshness(FreshnessEvent::Stale { about, .. }) => about.contains(&Subject::MusicLibrary),
        _ => false,
    }
}

/// Où en est Octave. `entered` : une page d'Octave le demande, la photographie du prochain lancement se tient à jour.
pub async fn mode_now(context: &CoreContext, entered: bool) -> ModeNow {
    let first = context.with_state(|book: &mut ModeBook| {
        book.entered |= entered;
        !std::mem::replace(&mut book.following, true)
    });
    if first {
        let listener = context.clone();
        context.events.subscribe_typed(move |event| {
            if concerns(event) {
                refresh(&listener);
            }
        });
    }
    let view = look(context).await;
    context.with_state(|book: &mut ModeBook| book.told = Some(view.clone()));
    let known = context.read_state(|book: &ModeBook| book.status.is_some());
    if first || !known {
        refresh(context);
    }
    view
}
