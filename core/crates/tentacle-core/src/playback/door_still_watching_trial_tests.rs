//! L'essai de « Vous regardez encore ? » et le battement du minuteur PAR LA
//! PORTE : armé depuis les Réglages, joué quand le temps avance, consommé par
//! la question — ou éteint de lui-même s'il est oublié.

use serde_json::{Value, json};

use super::door_outage_tests::Player;
use super::door_still_watching_tests::{Account, KEY, copy_text, settings};
use crate::host::testing::TestHost;
use crate::playback::still_watching::{STILL_WATCHING_TRIAL_AFTER_MS, STILL_WATCHING_TRIAL_TTL_MS};

/// Le réglage par défaut du compte, déjà prouvé : une heure et demie, dix secondes.
const PROVEN: &str = r#"{"supported":true,"settings":{"enabled":true,"afterMs":5400000,"countdownMs":10000}}"#;

/// Bat le minuteur toutes les secondes, la lecture tournant, pendant `seconds` ;
/// rend le dernier battement.
fn beat_for(player: &Player, session: &mut Value, seconds: u64) -> Value {
    let mut last = Value::Null;
    for _ in 0..seconds {
        player.host.advance(1_000);
        last = player.ask(json!({ "type": "stillWatchingBeat", "session": session, "playing": true }));
        *session = last["session"].clone();
    }
    last
}

fn armed(player: &Player) -> Value {
    player.ask(json!({ "type": "stillWatchingTrial" }))["armed"].clone()
}

fn trial_said(armed: bool) -> Value {
    json!({ "domain": "playback", "type": "stillWatchingTrial", "armed": armed })
}

#[test]
fn a_trial_armed_from_the_settings_is_played_when_time_passes_then_consumed() {
    let player = Player::new();
    let idle = player.host.alive_tasks();
    player.host.platform.set_item(KEY, PROVEN);
    assert_eq!(armed(&player), false);
    assert_eq!(
        player.ask(json!({ "type": "armStillWatchingTrial" })),
        json!({ "armed": true })
    );
    assert_eq!(player.said(), vec![trial_said(true)]);

    // La lecture commence : le premier battement pose l'heure, rien n'est encore compté.
    let first = player.ask(json!({ "type": "stillWatchingBeat", "playing": true }));
    assert_eq!(first["active"], true);
    assert_eq!(first["session"]["phase"], "watching");
    let mut session = first["session"].clone();

    // Dix-neuf secondes sans geste : toujours rien. À vingt, la question — pas à une heure et demie.
    let seconds = (STILL_WATCHING_TRIAL_AFTER_MS / 1_000.0) as u64;
    let quiet = beat_for(&player, &mut session, seconds - 1);
    assert_eq!(quiet["session"]["phase"], "watching");
    assert!(player.said().is_empty());
    let asked = beat_for(&player, &mut session, 1);
    assert_eq!(asked["session"]["phase"], "asking");
    assert_eq!(asked["phaseChanged"], true);
    assert_eq!(asked["needsPause"], false);
    // Le décompte est celui du COMPTE : l'essai n'avance que la question.
    assert_eq!(asked["remainingMs"], json!(10_000.0));
    assert_eq!(asked["countdownMs"], json!(10_000.0));
    // La question posée, l'essai a servi : les Réglages l'apprennent.
    assert_eq!(player.said(), vec![trial_said(false)]);
    assert_eq!(armed(&player), false);

    // Sans réponse, la pause à l'expiration du décompte.
    let counting = beat_for(&player, &mut session, 9);
    assert_eq!(counting["session"]["phase"], "asking");
    assert_eq!(counting["remainingMs"], json!(1_000.0));
    let paused = beat_for(&player, &mut session, 1);
    assert_eq!(paused["session"]["phase"], "paused");
    assert_eq!(paused["needsPause"], true);

    // L'essai consommé : une lecture relancée retrouve le réglage du compte.
    let mut again = Value::Null;
    let later = beat_for(&player, &mut again, seconds + 5);
    assert_eq!(later["session"]["phase"], "watching");
    assert_eq!(
        player.host.alive_tasks(),
        idle,
        "la minuterie de l'essai est tombée avec lui"
    );
}

#[test]
fn a_forgotten_trial_goes_out_by_itself_and_a_cancelled_one_leaves_no_timer() {
    let player = Player::new();
    let idle = player.host.alive_tasks();
    player.ask(json!({ "type": "armStillWatchingTrial" }));
    player.host.advance(STILL_WATCHING_TRIAL_TTL_MS as u64 - 1);
    assert_eq!(armed(&player), true);
    assert_eq!(player.said(), vec![trial_said(true)]);
    // Oublié dix minutes : il s'éteint, et le dit sans qu'on le demande.
    player.host.advance(1);
    assert_eq!(player.said(), vec![trial_said(false)]);
    assert_eq!(armed(&player), false);

    // Réarmé puis abandonné : plus rien ne tombera.
    player.ask(json!({ "type": "armStillWatchingTrial" }));
    player.host.advance(60_000);
    // Réarmer repart de zéro : l'échéance d'avant ne vaut plus.
    player.ask(json!({ "type": "armStillWatchingTrial" }));
    player.host.advance(STILL_WATCHING_TRIAL_TTL_MS as u64 - 60_000);
    assert_eq!(
        armed(&player),
        true,
        "l'ancienne échéance est tombée avec l'ancien essai"
    );
    assert_eq!(
        player.ask(json!({ "type": "cancelStillWatchingTrial" })),
        json!({ "armed": false })
    );
    assert_eq!(
        player.said(),
        vec![trial_said(true), trial_said(true), trial_said(false)]
    );
    player.host.advance(STILL_WATCHING_TRIAL_TTL_MS as u64);
    assert!(player.said().is_empty());
    assert_eq!(player.host.alive_tasks(), idle);
}

#[test]
fn the_timer_stays_off_until_the_account_proved_the_setting_and_when_it_is_switched_off() {
    // Rien de prouvé (serveur d'avant, premier lancement) : le minuteur ne tourne pas, essai ou non.
    let player = Player::new();
    player.ask(json!({ "type": "armStillWatchingTrial" }));
    let mut session = Value::Null;
    let off = beat_for(&player, &mut session, 30);
    assert_eq!(off["active"], false);
    assert_eq!(off["session"]["phase"], "watching");
    assert_eq!(off["session"]["watchedMs"], json!(0.0));
    assert_eq!(off["needsPause"], false);
    assert_eq!(armed(&player), true, "l'essai n'a pas servi");

    // Prouvé par le compte, puis coupé par l'utilisateur : l'essai ne rallume rien.
    for account in Account::both() {
        let player = &account.player;
        player.ask(json!({ "type": "syncStillWatching" }));
        let mut session = Value::Null;
        assert_eq!(beat_for(player, &mut session, 3)["active"], true, "{}", account.name);
        assert_eq!(session["watchedMs"], json!(2_000.0));
        player.ask(json!({ "type": "setStillWatching", "patch": { "enabled": false } }));
        player.ask(json!({ "type": "armStillWatchingTrial" }));
        let off = beat_for(player, &mut session, 30);
        assert_eq!(off["active"], false, "{}", account.name);
        assert_eq!(off["session"]["watchedMs"], json!(0.0));
    }
}

#[test]
fn a_server_that_does_not_declare_the_feature_silences_it_copy_included() {
    // Un serveur d'avant : la copie laissée par un serveur plus récent s'éteint.
    let older = Account::server(&[]);
    let platform = &older.player.host.platform;
    platform.set_item(KEY, &copy_text(true, true, 7_200_000, 30_000));
    let synced = older.player.ask(json!({ "type": "syncStillWatching" }));
    assert_eq!(
        synced,
        json!({ "supported": false, "available": false, "settings": settings(true, 7_200_000, 30_000) })
    );
    assert_eq!(platform.item(KEY), Some(copy_text(false, true, 7_200_000, 30_000)));
    assert!(older.asked().is_empty(), "sa route n'est jamais demandée");
    // Le minuteur ne tourne plus.
    let beat = older
        .player
        .ask(json!({ "type": "stillWatchingBeat", "playing": true }));
    assert_eq!(beat["active"], false);

    // Un serveur dont la configuration n'a pas répondu : rien ne bouge, rien n'est demandé.
    let silent = Player::on(TestHost::with_server_session());
    silent
        .host
        .platform
        .set_item(KEY, &copy_text(true, true, 7_200_000, 30_000));
    let before = silent.host.http.requests().len();
    let kept = silent.ask(json!({ "type": "syncStillWatching" }));
    assert_eq!(kept["supported"], true, "hors ligne, la dernière réponse fait foi");
    assert_eq!(kept["available"], false);
    assert_eq!(silent.host.http.requests().len(), before);
    assert!(silent.said().is_empty());
}
