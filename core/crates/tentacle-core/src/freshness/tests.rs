//! Le tableau ne nomme que des intentions qui existent ; ce qui se périme, se garde et s'oublie, par la porte.

use std::any::TypeId;
use std::cell::RefCell;
use std::collections::{BTreeMap, HashSet};
use std::rc::Rc;

use serde_json::{Value, json};
use ts_rs::{Config, TS, TypeVisitor};

use super::key::{IntentKey, SPLITS};
use super::reads::READS;
use super::stale::{ECHO_MS, of_carousel};
use super::views::VIEWS;
use super::writes::WRITES;
use super::*;
use crate::door::{Event, Intent};
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};
use crate::library::LibraryEvent;

// ── le tableau ──────────────────────────────────────────────────────────────

/// Toutes les variantes de la porte : `domaine.type` → ses champs tels qu'ils s'écrivent.
struct Doors {
    config: Config,
    seen: HashSet<TypeId>,
    /// `type` → texte de sa variante, tous domaines mêlés.
    found: BTreeMap<String, String>,
}

impl TypeVisitor for Doors {
    fn visit<T: TS + 'static + ?Sized>(&mut self) {
        if !self.seen.insert(TypeId::of::<T>()) {
            return;
        }
        // Seul un type qui a son fichier s'écrit seul (un couple, non).
        let inline = T::output_path().map(|_| T::inline(&self.config)).unwrap_or_default();
        for variant in inline.split("{ \"type\": \"").skip(1) {
            if let Some((name, rest)) = variant.split_once('"') {
                self.found.entry(name.to_owned()).or_insert_with(|| rest.to_owned());
            }
        }
        T::visit_dependencies(self);
    }
}

fn doors() -> BTreeMap<String, String> {
    let mut doors = Doors {
        config: Config::default(),
        seen: HashSet::new(),
        found: BTreeMap::new(),
    };
    doors.visit::<Intent>();
    doors.found
}

fn keys() -> impl Iterator<Item = &'static str> {
    (READS.iter().map(|read| read.key))
        .chain(WRITES.iter().map(|write| write.key))
        .chain(SPLITS.iter().map(|split| split.key))
}

#[test]
fn every_line_names_an_intention_that_exists() {
    let doors = doors();
    assert!(doors.len() > 700, "la porte n'est plus lue : {} variantes", doors.len());
    for key in keys().filter(|key| key.contains('.')) {
        let name = key.split(['.', ':']).nth(1).unwrap();
        assert!(doors.contains_key(name), "{key} : aucune intention de ce `type`");
        // Un domaine inconnu est une intention illisible ; un domaine connu, un champ qui manque.
        let domain = key.split('.').next().unwrap();
        let refused = serde_json::from_value::<Intent>(json!({ "domain": domain, "type": "?" })).unwrap_err();
        assert!(
            !refused.to_string().contains("unknown variant `")
                || !refused.to_string().contains(&format!("`{domain}`,")),
            "{key}"
        );
    }
    for split in SPLITS {
        let name = split.key.split('.').nth(1).unwrap();
        let field = split.field.split('.').next().unwrap();
        // La musique porte l'appel d'un autre type, à plat ; un ordre, un texte libre.
        assert!(
            split.key.starts_with("octave.") || doors[name].contains(field),
            "{} : pas de champ `{field}`",
            split.key
        );
    }
    for write in WRITES {
        if let Some((read, fields)) = write.reread {
            assert!(
                doors.contains_key(read),
                "{} : la lecture {read} n'existe pas",
                write.key
            );
            for field in fields {
                assert!(doors[read].contains(field), "{read} n'a pas de champ `{field}`");
            }
        }
    }
}

#[test]
fn a_name_is_written_once_and_a_value_only_where_a_field_counts() {
    for (table, names) in [
        ("reads", READS.iter().map(|read| read.key).collect::<Vec<_>>()),
        ("writes", WRITES.iter().map(|write| write.key).collect()),
        ("views", VIEWS.iter().map(|view| view.name).collect()),
    ] {
        let unique: HashSet<_> = names.iter().collect();
        assert_eq!(unique.len(), names.len(), "{table} : un nom y est deux fois");
    }
    for key in keys() {
        if let Some((name, _)) = key.split_once(':') {
            assert!(
                SPLITS.iter().any(|split| split.key == name),
                "{key} : aucun champ ne le distingue"
            );
        }
    }
}

#[test]
fn a_typed_intention_and_its_json_have_the_same_name() {
    for (intent, name, narrowed) in [
        (
            json!({ "domain": "library", "type": "homePage" }),
            "library.homePage",
            None,
        ),
        (
            json!({ "domain": "library", "type": "homeRowCards", "row": "resume" }),
            "library.homeRowCards",
            Some("library.homeRowCards:resume"),
        ),
        (
            json!({ "domain": "library", "type": "ficheRow", "row": { "kind": "seasons", "seriesId": "é" } }),
            "library.ficheRow",
            Some("library.ficheRow:seasons"),
        ),
        (
            json!({ "domain": "octave", "type": "music", "call": "liked" }),
            "octave.music",
            Some("octave.music:liked"),
        ),
        // Une longue intention accentuée : le nom se lit sans l'écrire en entier.
        (
            json!({ "domain": "library", "type": "searchItems", "query": "é".repeat(4_000) }),
            "library.searchItems",
            None,
        ),
    ] {
        let wanted = IntentKey {
            name: name.to_owned(),
            narrowed: narrowed.map(str::to_owned),
            written: false,
        };
        assert_eq!(IntentKey::of_json(&intent).as_ref(), Some(&wanted));
        let typed: Intent = serde_json::from_value(intent).unwrap();
        assert_eq!(IntentKey::of(&typed), Some(wanted));
    }
}

#[test]
fn the_most_precise_line_wins_then_the_type_then_the_domain() {
    let find = |intent: Value| {
        let key = IntentKey::of_json(&intent).unwrap();
        key.find(READS, |read| read.key).map(|read| read.key)
    };
    assert_eq!(
        find(json!({ "domain": "library", "type": "homeRowCards", "row": "latest" })),
        Some("library.homeRowCards:latest")
    );
    assert_eq!(
        find(json!({ "domain": "accounts", "type": "prefRead", "document": "reco" })),
        Some("accounts.prefRead")
    );
    assert_eq!(
        find(json!({ "domain": "text", "type": "monthNames", "lang": "fr" })),
        Some("text")
    );
    assert_eq!(find(json!({ "domain": "library", "type": "cardMeta" })), None);
}

// ── ce qui se périme ────────────────────────────────────────────────────────

/// Les annonces de fraîcheur entendues, dans l'ordre.
fn heard(host: &TestHost) -> Rc<RefCell<Vec<FreshnessEvent>>> {
    let heard: Rc<RefCell<Vec<FreshnessEvent>>> = Rc::default();
    let sink = heard.clone();
    host.core().subscribe_typed(move |event| {
        if let Event::Freshness(event) = event {
            sink.borrow_mut().push(event.clone());
        }
    });
    heard
}

fn home_update(carousels: &[&str]) -> Event {
    Event::Library(LibraryEvent::HomeUpdate {
        user_id: None,
        carousels: carousels.iter().map(|name| (*name).to_owned()).collect(),
        query_keys: Vec::new(),
    })
}

fn stale(about: &[Subject], titles: Option<&[&str]>) -> FreshnessEvent {
    FreshnessEvent::Stale {
        about: about.to_vec(),
        titles: titles.map(|ids| ids.iter().map(|id| (*id).to_owned()).collect()),
        names: None,
        here: false,
    }
}

/// La même, d'un geste de cet appareil.
fn here(event: FreshnessEvent) -> FreshnessEvent {
    match event {
        FreshnessEvent::Stale {
            about, titles, names, ..
        } => FreshnessEvent::Stale {
            about,
            titles,
            names,
            here: true,
        },
        other => other,
    }
}

#[test]
fn a_stopped_playback_perishes_resume_and_the_fiches_and_not_the_latest_additions() {
    let host = TestHost::with_server_session();
    let heard = heard(&host);
    crate::library::live::gesture::tell_stop(&host.context());
    assert_eq!(
        *heard.borrow(),
        [here(stale(
            &[Subject::Resume, Subject::NextUp, Subject::Watched],
            Some(&[])
        ))]
    );
    for row in ["latest", "favorites", "watchlist"] {
        let key = IntentKey::of_json(&json!({ "domain": "library", "type": "homeRowCards", "row": row })).unwrap();
        let read = key.find(READS, |read| read.key).unwrap();
        assert!(!read.about.contains(&Subject::Resume), "{row}");
        assert_eq!(
            read.titles,
            Titles::IfShown,
            "{row} : seulement si elle montre le titre"
        );
    }
}

#[test]
fn the_echo_of_a_gesture_made_here_perishes_nothing_and_later_news_does() {
    let host = TestHost::with_server_session();
    let context = host.context();
    let heard = heard(&host);
    crate::library::live::gesture::tell_stop(&context);
    heard.borrow_mut().clear();
    // Le `home:update` que le serveur retient jusqu'à cinq secondes.
    host.advance(5_000);
    context.events.emit(&home_update(&["continue_watching"]));
    assert_eq!(*heard.borrow(), [], "l'accueil est déjà relu");
    // Un AJOUT dans la même fenêtre n'est pas un écho.
    context.events.emit(&home_update(&["recently_added"]));
    assert_eq!(*heard.borrow(), [stale(&[Subject::Latest, Subject::Libraries], None)]);
    heard.borrow_mut().clear();
    host.advance(ECHO_MS as u64);
    context.events.emit(&home_update(&["continue_watching"]));
    assert_eq!(*heard.borrow(), [stale(&[Subject::Resume, Subject::NextUp], Some(&[]))]);
}

#[test]
fn a_notification_right_after_reading_another_is_never_taken_for_an_echo() {
    let host = TestHost::with_server_session();
    let context = host.context();
    let heard = heard(&host);
    super::stale::after(&context, &[Subject::Notifications]);
    context.events.emit(&home_update(&["notifications"]));
    assert_eq!(
        *heard.borrow(),
        [
            here(stale(&[Subject::Notifications], None)),
            stale(&[Subject::Notifications, Subject::Tickets], None)
        ]
    );
}

#[test]
fn a_favorite_names_its_title_and_a_gesture_in_flight_says_nothing() {
    let host = TestHost::with_direct_session();
    host.http.handle(|request| {
        (request.method == HttpMethod::Post).then(|| Ok(json_response(200, r#"{"IsFavorite":true}"#)))
    });
    let heard = heard(&host);
    host.ask(json!({ "domain": "library", "type": "setUserData", "toggle": "favorite", "itemId": "m", "on": true }));
    let heard = heard.borrow();
    assert!(heard.contains(&here(stale(&[], Some(&["m"])))), "{heard:?}");
    assert!(
        heard.contains(&here(stale(&[Subject::Favorites], Some(&[])))),
        "{heard:?}"
    );
    assert_eq!(heard.len(), 2, "{heard:?}");
}

#[test]
fn the_server_speaks_of_every_row_after_a_favorite_and_only_the_favorites_are_read_again() {
    let host = TestHost::with_server_session();
    host.http.handle(|request| {
        (request.method == HttpMethod::Post).then(|| Ok(json_response(200, r#"{"IsFavorite":true}"#)))
    });
    host.ask(json!({ "domain": "library", "type": "setUserData", "toggle": "favorite", "itemId": "m", "on": true }));
    let heard = heard(&host);
    host.advance(1_000);
    for carousel in ["continue_watching", "next_up", "watched", "watchlist", "favorites"] {
        host.context().events.emit(&home_update(&[carousel]));
    }
    assert_eq!(*heard.borrow(), []);
}

#[test]
fn a_refused_favorite_changed_nothing() {
    let host = TestHost::with_direct_session();
    let heard = heard(&host);
    let refused = host
        .ask(json!({ "domain": "library", "type": "setUserData", "toggle": "favorite", "itemId": "m", "on": true }));
    assert_eq!(refused["status"], "refused", "{refused}");
    assert_eq!(*heard.borrow(), []);
}

#[test]
fn a_gesture_tells_what_it_changes_once_it_succeeded_and_never_when_refused() {
    let host = TestHost::with_server_session();
    let heard = heard(&host);
    let read = json!({ "domain": "community", "type": "notificationsRead", "id": "n" });
    let refused = host.ask(read.clone());
    assert_eq!(refused["status"], "refused", "{refused}");
    assert_eq!(*heard.borrow(), []);
    host.http.handle(|request| {
        path_and_query(&request.url)
            .starts_with("/api/notifications")
            .then(|| Ok(json_response(200, r#"{"success":true}"#)))
    });
    let done = host.ask(read);
    assert_eq!(done["status"], "ok", "{done}");
    assert_eq!(*heard.borrow(), [here(stale(&[Subject::Notifications], None))]);
}

#[test]
fn reading_the_family_is_not_a_gesture_and_changing_it_is() {
    let changed = |intent: serde_json::Value| super::stale::changed_by(&IntentKey::of_json(&intent).unwrap());
    assert_eq!(changed(json!({ "domain": "family", "type": "familyPage" })), None);
    let pin = json!({ "domain": "family", "type": "familySetGuestPin", "userId": "u" });
    assert_eq!(changed(pin), Some(&[Subject::Family][..]));
}

#[test]
fn another_account_forgets_everything_and_a_new_name_only_reads_again() {
    let host = TestHost::with_server_session();
    let context = host.context();
    let view = context.session.current().unwrap().view();
    let heard = heard(&host);
    let changed = |session| Event::Session(crate::session::SessionEvent::Changed { session });
    context.events.emit(&changed(Some(view.clone())));
    heard.borrow_mut().clear();
    let renamed = crate::session::SessionView {
        user_name: "Autre nom".into(),
        ..view.clone()
    };
    context.events.emit(&changed(Some(renamed)));
    context.events.emit(&changed(None));
    assert_eq!(
        *heard.borrow(),
        [
            FreshnessEvent::Everything { forget: false },
            FreshnessEvent::Everything { forget: true }
        ]
    );
}

#[test]
fn the_rows_of_the_server_have_their_subject() {
    for carousel in [
        "continue_watching",
        "recently_added",
        "next_up",
        "trending",
        "featured",
        "watchlist",
        "favorites",
        "watched",
        "notifications",
        "vigie-calendar",
    ] {
        let (about, _) = of_carousel(carousel);
        assert!(!about.is_empty(), "{carousel}");
        for subject in about {
            assert!(
                READS.iter().any(|read| read.about.contains(subject)),
                "{subject:?} : aucune lecture n'en parle"
            );
        }
    }
}

// ── ce qui se garde pour l'ouverture ────────────────────────────────────────

fn kept(host: &TestHost) -> Vec<Value> {
    let reply = host.ask(json!({ "domain": "freshness", "type": "launch" }));
    reply["data"].as_array().cloned().unwrap_or_else(|| panic!("{reply}"))
}

#[test]
fn the_first_screen_is_kept_with_its_question_and_nothing_else_is() {
    let host = TestHost::with_direct_session();
    host.http
        .handle(|_| Some(Ok(json_response(200, r#"{"Items":[],"TotalRecordCount":0}"#))));
    assert_eq!(kept(&host), Vec::<Value>::new());
    let resume = json!({ "domain": "library", "type": "homeRowCards", "row": "resume" });
    let shown = host.ask(resume.clone());
    assert_eq!(shown["status"], "ok", "{shown}");
    let grid = host.ask(json!({ "domain": "library", "type": "searchItems", "query": "a" }));
    assert_eq!(grid["status"], "ok", "{grid}");
    let kept = kept(&host);
    assert_eq!(kept.len(), 1, "{kept:?}");
    assert_eq!(kept[0]["intent"], resume);
    assert_eq!(kept[0]["data"], shown["data"]);
}

#[test]
fn a_refusal_and_a_missing_session_keep_nothing() {
    let host = TestHost::with_direct_session();
    let refused = host.ask(json!({ "domain": "library", "type": "homeRowCards", "row": "resume" }));
    assert_eq!(refused["status"], "refused", "{refused}");
    assert_eq!(kept(&host), Vec::<Value>::new());
    assert_eq!(kept(&TestHost::new()), Vec::<Value>::new());
}
