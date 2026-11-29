//! La coquille de lecture éprouvée PAR LA PORTE, comme un lecteur s'en sert :
//! des faits à chaque pas, l'horloge du cœur qui avance, des gestes.

use serde_json::{Value, json};

use crate::host::testing::TestHost;

struct Player {
    host: TestHost,
    facts: Value,
}

fn intro() -> Value {
    json!({ "type": "Intro", "startMs": 10_000, "endMs": 70_000, "source": "jellyfin",
            "endsAtMediaEnd": false, "hasContentAfter": true })
}

fn outro() -> Value {
    json!({ "type": "Outro", "startMs": 1_300_000, "endMs": 1_440_000, "source": "jellyfin",
            "endsAtMediaEnd": true, "hasContentAfter": false })
}

impl Player {
    /// Un épisode de 24 min avec une intro et un générique, un suivant connu.
    fn episode() -> Self {
        let host = TestHost::new();
        let settings = host.ask(json!({ "domain": "playback", "type": "defaultPlaybackSettings" }))["data"].clone();
        let facts = json!({
            "itemId": "episode-1", "isEpisode": true, "hasNextEpisode": true,
            "positionSeconds": 0, "durationSeconds": 1_440, "hasStarted": true, "playbackEnded": false,
            "segments": [intro(), outro()], "runtimeMs": 1_440_000, "settings": settings,
        });
        Self { host, facts }
    }

    fn set(&mut self, key: &str, value: Value) -> &mut Self {
        self.facts[key] = value;
        self
    }

    fn at(&mut self, seconds: f64) -> &mut Self {
        self.set("positionSeconds", json!(seconds))
    }

    fn step(&self, gesture: Option<Value>) -> Value {
        let reply = self.host.ask(json!({
            "domain": "playback", "type": "overlayFrame", "session": "lecteur", "facts": self.facts, "gesture": gesture,
        }));
        assert_eq!(reply["status"], "ok", "{reply}");
        reply["data"].clone()
    }

    fn frame(&self) -> Value {
        self.step(None)
    }

    fn gesture(&self, kind: &str) -> Value {
        self.step(Some(json!({ "kind": kind })))
    }

    /// Avance l'horloge du cœur pas à pas, comme un lecteur qui redonne ses faits.
    fn run(&self, ms: u64, every: u64) -> Vec<Value> {
        let mut effects = Vec::new();
        let mut elapsed = 0;
        while elapsed < ms {
            self.host.advance(every);
            elapsed += every;
            effects.extend(self.frame()["effects"].as_array().cloned().unwrap_or_default());
        }
        effects
    }
}

#[test]
fn nothing_shows_before_the_intro_then_its_button_counts_down_and_skips_by_itself() {
    let mut player = Player::episode();
    let before = player.at(5.0).frame();
    assert_eq!(before["overlay"], json!({ "kind": "none" }));
    assert_eq!(before["frameInMs"], 1_000.0);

    let inside = player.at(20.0).frame();
    assert_eq!(inside["overlay"]["kind"], "skip");
    assert_eq!(inside["overlay"]["labelKey"], "skipIntro");
    assert_eq!(inside["overlay"]["auto"], true);
    // Le décompte court : la coquille demande des pas fins.
    assert_eq!(inside["frameInMs"], 250.0);
    let total = inside["countdownTotals"]["skipMs"].as_f64().unwrap_or_default();
    assert!(total > 0.0, "{inside}");
    assert_eq!(inside["overlay"]["countdownSeconds"], (total / 1000.0).ceil());

    // Le saut part SEUL à l'échéance — une fois, vers la fin de l'intro.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let effects = player.run(total as u64 + 500, 250);
    assert_eq!(effects, vec![json!({ "kind": "seek", "toMs": 70_000.0 })]);
}

#[test]
fn the_cross_mutes_the_passage_and_rewinding_behind_the_refusal_offers_it_again() {
    let mut player = Player::episode();
    assert_eq!(player.at(20.0).frame()["overlay"]["kind"], "skip");
    let refused = player.gesture("dismiss");
    assert_eq!(
        refused["effects"],
        json!([{ "kind": "segmentDismissNotify", "segmentType": "Intro" }])
    );
    assert_eq!(
        refused["mutedSegments"],
        json!([{ "segmentType": "Intro", "atMs": 20_000.0 }])
    );
    assert_eq!(refused["overlay"], json!({ "kind": "none" }));
    // Le décompte ne court plus : rien ne part tout seul.
    assert!(player.run(10_000, 250).is_empty());
    // Avec l'habillage, le bouton reparaît — sans croix.
    let with_controls = player.set("controlsVisible", json!(true)).frame();
    assert_eq!(with_controls["overlay"]["kind"], "skip");
    assert_eq!(with_controls["overlay"]["dismissible"], false);
    // Revenir derrière l'endroit du refus le lève ; rentrer dans le passage redemande le bouton.
    let rewound = player.set("controlsVisible", json!(false)).at(5.0).frame();
    assert_eq!(rewound["mutedSegments"], json!([]));
    assert_eq!(player.at(12.0).frame()["overlay"]["kind"], "skip");
}

#[test]
fn skip_now_jumps_to_the_end_of_the_intro_at_once() {
    let mut player = Player::episode();
    player.at(20.0).frame();
    let skipped = player.gesture("skipNow");
    assert_eq!(skipped["effects"], json!([{ "kind": "seek", "toMs": 70_000.0 }]));
}

#[test]
fn the_credits_bring_the_next_episode_card_and_its_countdown_chains_the_episode() {
    let mut player = Player::episode();
    let card = player.at(1_310.0).frame();
    assert_eq!(card["overlay"]["kind"], "nextCard");
    assert_eq!(card["overlay"]["final"], false);
    assert_eq!(card["countdownTotals"]["nextMs"], 10_000.0);
    let effects = player.run(11_000, 250);
    assert_eq!(effects, vec![json!({ "kind": "nextEpisode" })]);
}

#[test]
fn a_refused_card_does_not_chain_and_the_end_poster_waits_at_the_end() {
    let mut player = Player::episode();
    player.at(1_310.0).frame();
    let refused = player.gesture("dismiss");
    assert_eq!(refused["effects"], json!([{ "kind": "nextDismissNotify" }]));
    assert!(player.run(11_000, 250).is_empty());
    let ended = player.set("playbackEnded", json!(true)).frame();
    assert_eq!(ended["overlay"]["kind"], "nextCard");
    assert_eq!(ended["overlay"]["final"], true);
}

#[test]
fn a_film_that_ends_leaves_the_player_once() {
    let mut player = Player::episode();
    player
        .set("isEpisode", json!(false))
        .set("hasNextEpisode", json!(false))
        .set("segments", json!([]));
    player.at(1_000.0).frame();
    let ended = player.set("playbackEnded", json!(true)).frame();
    assert_eq!(ended["effects"], json!([{ "kind": "endOfPlayback" }]));
    assert_eq!(player.frame()["effects"], json!([]));
}

#[test]
fn a_new_episode_rearms_everything() {
    let mut player = Player::episode();
    player.at(20.0).frame();
    player.gesture("dismiss");
    let next = player.set("itemId", json!("episode-2")).at(20.0).frame();
    assert_eq!(next["mutedSegments"], json!([]));
    assert_eq!(next["overlay"]["kind"], "skip");
}

#[test]
fn in_a_room_the_skip_is_proposed_once_and_never_counted_locally() {
    let mut player = Player::episode();
    player.set("groupSession", json!(true)).set("proposesSkip", json!(true));
    let entering = player.at(20.0).frame();
    assert_eq!(
        entering["effects"],
        json!([{ "kind": "skipPropose", "segmentType": "Intro", "isEpisode": true,
                 "segmentStartMs": 10_000.0, "toMs": 70_000.0 }])
    );
    // Proposé une fois ; et aucun saut local : c'est la salle qui décompte.
    assert!(player.run(10_000, 250).is_empty());
    // Salle pas « tous prêts » : ni bouton ni proposition.
    let mut held = Player::episode();
    held.set("groupSession", json!(true)).set("groupSkipHeld", json!(true));
    assert_eq!(held.at(20.0).frame()["overlay"], json!({ "kind": "none" }));
}

#[test]
fn an_unknown_position_shows_nothing_and_a_scrub_hides_everything() {
    let mut player = Player::episode();
    assert_eq!(
        player.set("positionSeconds", Value::Null).frame()["overlay"],
        json!({ "kind": "none" })
    );
    assert_eq!(
        player.at(20.0).set("scrubbing", json!(true)).frame()["overlay"],
        json!({ "kind": "none" })
    );
}

#[test]
fn closing_a_session_forgets_it() {
    let mut player = Player::episode();
    player.at(20.0).frame();
    player.gesture("dismiss");
    let closed = player
        .host
        .ask(json!({ "domain": "playback", "type": "overlayClose", "session": "lecteur" }));
    assert_eq!(closed["status"], "ok");
    assert_eq!(player.frame()["mutedSegments"], json!([]));
}
