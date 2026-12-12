//! Les essais de `affinityEvents.test.ts`, portés : ce qu'un `wt:affinity` change
//! à l'écran en mode PARTAGÉ, et la relecture de l'état.

use serde_json::{Value, json};

use super::events::{EventContext, handle_message, reconcile};
use super::model::{AffinityMessage, AffinityState};
use super::store::{AffinityStore, ModalView, Toast};

fn state(seq: u32, extra: Value) -> Value {
    let mut base = json!({
        "sessionId": 1, "seq": seq, "kind": "movie", "startedBy": "a", "startedAt": 0, "deckSize": 10,
        "participants": [{ "userId": "a", "judged": 0, "joinedAt": 0 }, { "userId": "me", "judged": 0, "joinedAt": 1 }],
        "proposals": [],
    });
    if let (Some(base), Some(extra)) = (base.as_object_mut(), extra.as_object()) {
        base.extend(extra.clone());
    }
    base
}

fn matched(key: &str) -> Value {
    json!({ "key": key, "itemId": format!("it-{key}"), "mediaType": "movie", "title": format!("Titre {key}"),
        "year": 2020, "likedBy": ["a", "me"], "at": 1 })
}

fn msg(cause: &str, state: Value, extra: Value) -> AffinityMessage {
    let mut message = json!({ "type": "wt:affinity", "state": state, "cause": cause, "originUserId": "a" });
    if let (Some(message), Some(extra)) = (message.as_object_mut(), extra.as_object()) {
        message.extend(extra.clone());
    }
    serde_json::from_value(message).expect("message lisible")
}

fn name_of(id: Option<&str>) -> String {
    if id == Some("a") { "Alice".into() } else { String::new() }
}

struct Bench {
    store: AffinityStore,
    toasts: Vec<Toast>,
    watching: bool,
    deck_opened: u32,
}

impl Bench {
    fn new() -> Self {
        Self {
            store: AffinityStore::default(),
            toasts: Vec::new(),
            watching: false,
            deck_opened: 0,
        }
    }

    fn handle(&mut self, message: AffinityMessage) {
        let context = EventContext {
            self_id: "me",
            watching: self.watching,
            now: 1_000,
            name_of: &name_of,
        };
        let outcome = handle_message(&mut self.store, message, &context);
        self.toasts.extend(outcome.toasts);
        self.deck_opened += u32::from(outcome.deck_opened);
    }

    fn reconcile(&mut self) {
        let context = EventContext {
            self_id: "me",
            watching: self.watching,
            now: 1_000,
            name_of: &name_of,
        };
        self.toasts.extend(reconcile(&mut self.store, &context));
    }

    fn notice(&self) -> Option<&str> {
        self.store.notice.as_ref().map(|notice| notice.said.key.as_str())
    }

    fn toast_keys(&self) -> Vec<&str> {
        self.toasts.iter().map(|toast| toast.said.key.as_str()).collect()
    }
}

fn parsed(value: Value) -> Option<AffinityState> {
    serde_json::from_value(value).ok()
}

#[test]
fn ecarte_un_etat_plus_vieux_et_une_lecture_depassee() {
    let mut bench = Bench::new();
    bench.handle(msg("vote", state(5, json!({})), json!({})));
    bench.handle(msg("vote", state(4, json!({ "deckSize": 99 })), json!({})));
    assert_eq!(bench.store.state.as_ref().map(|state| state.seq), Some(5.0));
    let mark = bench.store.fetch_mark();
    bench.handle(msg("vote", state(6, json!({})), json!({})));
    assert!(!bench.store.apply_fetch(None, mark));
    assert_eq!(bench.store.state.as_ref().map(|state| state.seq), Some(6.0));
}

#[test]
fn lancee_par_l_autre_elle_s_ouvre_chez_moi_et_le_dit() {
    let mut bench = Bench::new();
    bench.handle(msg("start", state(1, json!({})), json!({})));
    assert!(bench.store.open && bench.store.view == ModalView::Deck);
    assert_eq!(bench.deck_opened, 1);
    assert_eq!(bench.notice(), Some("affinityStartedBy"));
    assert_eq!(
        bench.store.notice.as_ref().and_then(|n| n.said.name.as_deref()),
        Some("Alice")
    );
    assert!(bench.toasts.is_empty());
}

#[test]
fn lancee_par_moi_d_un_autre_appareil_elle_s_ouvre_ici_sans_rien_dire() {
    let mut bench = Bench::new();
    bench.handle(msg("start", state(1, json!({})), json!({ "originUserId": "me" })));
    assert!(bench.store.open && bench.store.view == ModalView::Deck);
    assert_eq!(bench.notice(), None);
}

#[test]
fn devant_un_film_un_avis_suffit() {
    let mut bench = Bench::new();
    bench.watching = true;
    bench.handle(msg("start", state(1, json!({})), json!({})));
    assert!(!bench.store.open);
    assert_eq!(bench.toast_keys(), ["affinityStartedBy"]);
}

#[test]
fn je_choisissais_un_type_l_autre_en_change_je_rejoins_sa_pile() {
    let mut bench = Bench::new();
    bench.store.open(Some(ModalView::Kinds));
    bench.handle(msg("switch", state(1, json!({ "kind": "series" })), json!({})));
    assert_eq!(bench.store.view, ModalView::Deck);
    assert_eq!(bench.notice(), Some("affinitySwitchedBy"));
}

#[test]
fn a_deux_l_autre_quitte_la_modale_se_ferme_avec_la_raison() {
    let mut bench = Bench::new();
    bench.handle(msg("start", state(1, json!({})), json!({})));
    bench.handle(msg("quit", Value::Null, json!({})));
    assert!(bench.store.state.is_none() && !bench.store.open && bench.store.notice.is_none());
    assert_eq!(bench.toast_keys(), ["affinityQuitBy"]);
}

#[test]
fn a_trois_un_depart_se_dit_dans_la_modale() {
    let mut bench = Bench::new();
    bench.handle(msg("start", state(1, json!({})), json!({})));
    bench.handle(msg("quit", state(2, json!({})), json!({})));
    assert!(bench.store.open);
    assert_eq!(bench.notice(), Some("affinityQuitBy"));
}

#[test]
fn continuer_a_swiper_d_un_autre_ou_un_dedit_se_disent() {
    let mut bench = Bench::new();
    bench.handle(msg("start", state(1, json!({})), json!({})));
    let proposals = json!({ "proposals": [matched("movie:7")] });
    bench.handle(msg("match", state(2, proposals), json!({ "matchKeys": ["movie:7"] })));
    assert!(bench.toasts.is_empty());
    bench.handle(msg(
        "dismiss",
        state(3, json!({})),
        json!({ "match": matched("movie:7") }),
    ));
    assert_eq!(bench.notice(), Some("affinityDismissedBy"));
    let title = bench.store.notice.as_ref().and_then(|n| n.said.title.clone());
    assert_eq!(title.as_deref(), Some("Titre movie:7"));
    bench.handle(msg(
        "unmatch",
        state(4, json!({})),
        json!({ "match": matched("movie:8") }),
    ));
    assert_eq!(bench.notice(), Some("affinityUnmatched"));
}

#[test]
fn ma_propre_reponse_ne_se_raconte_pas() {
    let mut bench = Bench::new();
    bench.handle(msg("start", state(1, json!({})), json!({})));
    let id = bench
        .store
        .notice
        .as_ref()
        .map(|notice| notice.id as u64)
        .unwrap_or_default();
    assert!(bench.store.clear_notice(id));
    let extra = json!({ "match": matched("movie:7"), "originUserId": "me" });
    bench.handle(msg("dismiss", state(2, json!({})), extra));
    assert_eq!(bench.notice(), None);
}

#[test]
fn qui_ne_swipe_pas_apprend_un_match_par_un_avis() {
    let mut bench = Bench::new();
    let extra = json!({
        "participants": [{ "userId": "a", "judged": 1, "joinedAt": 0 }, { "userId": "b", "judged": 1, "joinedAt": 0 }],
        "proposals": [matched("movie:7")],
    });
    bench.handle(msg("match", state(2, extra), json!({ "matchKeys": ["movie:7"] })));
    assert_eq!(bench.toast_keys(), ["affinityMatchTitle"]);
    assert_eq!(bench.toasts[0].said.title.as_deref(), Some("Titre movie:7"));
    assert_eq!(bench.toasts[0].tone, "success");
}

#[test]
fn un_match_lance_par_l_autre_pendant_que_je_swipais_je_suivrai() {
    let mut bench = Bench::new();
    bench.handle(msg("start", state(1, json!({})), json!({})));
    bench.handle(msg("launch", Value::Null, json!({ "match": matched("movie:7") })));
    assert!(!bench.store.open);
    assert_eq!(bench.toast_keys(), ["affinityLaunchedBy"]);
    assert!(bench.store.consume_launch_follow(1_500));
    assert!(!bench.store.consume_launch_follow(1_500));
}

#[test]
fn mon_propre_lancement_ferme_ma_modale_sans_rien_dire_ni_suivre() {
    let mut bench = Bench::new();
    bench.store.apply_push(parsed(state(1, json!({}))));
    bench.store.open(Some(ModalView::Deck));
    let extra = json!({ "match": matched("movie:7"), "originUserId": "me" });
    bench.handle(msg("launch", Value::Null, extra));
    assert!(!bench.store.open);
    assert!(bench.toasts.is_empty());
    assert!(!bench.store.consume_launch_follow(1_500));
}

#[test]
fn la_salle_passe_sous_deux_membres_la_modale_se_ferme() {
    let mut bench = Bench::new();
    bench.handle(msg("start", state(1, json!({})), json!({})));
    bench.handle(msg("end", Value::Null, json!({ "originUserId": null })));
    assert!(bench.store.state.is_none() && !bench.store.open);
    assert_eq!(bench.toast_keys(), ["affinityEnded"]);
}

#[test]
fn participant_apres_un_rechargement_la_pile_se_rouvre_pas_devant_un_film() {
    let mut bench = Bench::new();
    let mark = bench.store.fetch_mark();
    bench.store.apply_fetch(parsed(state(3, json!({}))), mark);
    bench.watching = true;
    bench.reconcile();
    assert!(!bench.store.open);
    bench.watching = false;
    bench.reconcile();
    assert!(bench.store.open && bench.store.view == ModalView::Deck);
}

#[test]
fn non_participant_rien_ne_s_ouvre() {
    let mut bench = Bench::new();
    let mark = bench.store.fetch_mark();
    let alone = json!({ "participants": [{ "userId": "a", "judged": 0, "joinedAt": 0 }] });
    bench.store.apply_fetch(parsed(state(3, alone)), mark);
    bench.reconcile();
    assert!(!bench.store.open);
}

#[test]
fn ma_pile_ouverte_sur_une_seance_disparue_se_ferme_et_le_dit() {
    let mut bench = Bench::new();
    bench.store.apply_push(parsed(state(1, json!({}))));
    bench.store.open(Some(ModalView::Deck));
    let mark = bench.store.fetch_mark();
    bench.store.apply_fetch(None, mark);
    bench.reconcile();
    assert!(!bench.store.open);
    assert_eq!(bench.toast_keys(), ["affinityClosed"]);
}

#[test]
fn masquee_pour_ouvrir_une_carte_une_relecture_ne_la_rouvre_pas() {
    let mut bench = Bench::new();
    bench.store.apply_push(parsed(state(1, json!({}))));
    bench.store.open(Some(ModalView::Deck));
    bench.store.hide();
    bench.reconcile();
    assert!(
        !bench.store.open && bench.store.state.is_some(),
        "la séance continue, la modale reste masquée"
    );
    // Rouverte par l'entrée du panneau : la pile, et une relecture la laisse ouverte.
    bench.store.open(None);
    bench.reconcile();
    assert!(bench.store.open && bench.store.view == ModalView::Deck);
}
