//! UN SAUT PERDU n'est pas la fin du film. Le bureau : ses sauts partent sans ordre du moteur (la barre, les flèches), il dit
//! où il a été envoyé, et il dit ce que mpv dit — qu'il est au bout.

use serde_json::{Value, json};

use super::kept::{listed, with_the_film_kept};
use super::{App, as_a_file, film, playing};

/// Le lecteur envoyé là : mpv annonce aussitôt sa cible, sans une image.
fn jumps(app: &App, aimed: f64) {
    let mut facts = playing(aimed);
    (facts["seeking"], facts["buffering"]) = (json!(true), json!(true));
    facts["aimedSeconds"] = json!(aimed);
    app.report(1, json!({ "facts": facts }));
}

/// Il atterrit à cet endroit, et le film y joue.
fn lands(app: &App, aimed: f64) {
    for seconds in [aimed, aimed + 0.5] {
        let mut facts = playing(seconds);
        facts["aimedSeconds"] = json!(aimed);
        app.report(1, json!({ "facts": facts }));
    }
}

/// mpv au bout : ce qu'il dit d'un saut auquel il renonce, à l'image près comme d'une vraie fin.
fn says_it_is_over(app: &App, aimed: f64) {
    let landed = json!([{ "kind": "seekLanded", "seconds": aimed }]);
    app.report(1, json!({ "notices": landed }));
    let mut facts = playing(6000.0);
    facts["aimedSeconds"] = json!(aimed);
    app.report(1, json!({ "facts": facts }));
    facts["phase"] = json!("ended");
    app.report(1, json!({ "facts": facts }));
    app.report(1, json!({ "notices": [{ "kind": "ended" }] }));
}

/// Le film, avec un titre à enchaîner derrière.
fn plays_with_a_next_title() -> App {
    let mut app = App::direct(film(0.0), as_a_file());
    let next = json!({ "itemId": "film2", "title": "La suite", "imageUrl": null, "description": null });
    let opened = app.ask(json!({
        "type": "openSession", "target": { "itemId": "film1" }, "setup": App::setup(), "neighbours": { "next": next },
    }));
    app.session = opened["session"].as_u64().expect("un numéro de séance");
    app.host.settle();
    app.starts(1, 0.0);
    app.plays(1, 240.0);
    app
}

/// Le film s'est cru fini : il quitte, ou montre l'affiche de fin et son décompte.
fn over(app: &App) -> bool {
    let card = |news: &Value| news["view"]["overlay"]["final"] == true;
    !app.told("leave").is_empty() || app.told("overlay").iter().any(card)
}

fn furthest_told(app: &App) -> f64 {
    app.reports().iter().map(|(_, at)| *at).fold(0.0, f64::max)
}

#[test]
fn a_jump_lost_while_jellyfin_is_down_is_neither_the_end_nor_the_next_title() {
    let app = plays_with_a_next_title();
    app.health("down");
    jumps(&app, 3000.0);
    says_it_is_over(&app, 3000.0);
    app.host.advance(60_000);
    assert!(!over(&app), "{:?}", app.told("leave"));
    let state = app.state();
    assert_eq!(state["problem"], Value::Null, "la panne le dit déjà : {state}");
    assert_eq!(state["seekTarget"], 3000.0, "la barre reste où l'on allait");
    assert!(furthest_told(&app) <= 3000.0, "{:?}", app.reports());

    // Jellyfin revient : le film se rouvre où l'on allait, comme après une coupure ordinaire.
    app.health("up");
    app.host.advance(5_000);
    let loads = app.orders("load");
    assert_eq!(loads.len(), 2, "{}", app.state());
    assert_eq!(loads[1]["load"]["startSeconds"], 3000.0);
    assert_eq!(app.state()["seekTarget"], Value::Null);
}

#[test]
fn a_jump_lost_with_the_connection_alone_reopens_at_once() {
    let app = plays_with_a_next_title();
    jumps(&app, 3000.0);
    says_it_is_over(&app, 3000.0);
    let loads = app.orders("load");
    assert_eq!(loads.len(), 2, "{}", app.state());
    assert_eq!(loads[1]["load"]["startSeconds"], 3000.0);
    assert!(!over(&app));
}

#[test]
fn a_jump_lost_before_the_outage_is_known_still_reopens_there_when_jellyfin_is_back() {
    let app = plays_with_a_next_title();
    // Coupé net : mpv renonce aussitôt, la santé de Jellyfin n'a encore rien dit. Le film se rouvre, et se fait refuser.
    app.jellyfin.borrow_mut().silent = true;
    jumps(&app, 3000.0);
    says_it_is_over(&app, 3000.0);
    app.host.advance(1_000);
    app.health("down");
    app.host.advance(45_000);
    assert!(!over(&app));
    assert_eq!(app.orders("load").len(), 1, "rien n'a pu se rouvrir");

    app.jellyfin.borrow_mut().silent = false;
    app.health("up");
    app.host.advance(20_000);
    let loads = app.orders("load");
    assert_eq!(loads.len(), 2, "{}", app.state());
    assert_eq!(loads[1]["load"]["startSeconds"], 3000.0);
    assert_eq!(app.state()["problem"], Value::Null);
}

#[test]
fn a_film_closed_after_a_lost_jump_keeps_the_place_aimed_at() {
    let app = plays_with_a_next_title();
    app.health("down");
    jumps(&app, 3000.0);
    says_it_is_over(&app, 3000.0);
    app.close();
    app.host.advance(1_000);
    assert!(furthest_told(&app) <= 3000.0, "jamais vu : {:?}", app.reports());
}

#[test]
fn a_real_jump_to_the_end_is_the_end() {
    let app = plays_with_a_next_title();
    // La barre glissée d'un trait : des endroits où le film n'a pas eu le temps de jouer, puis la fin.
    for aimed in [2000.0, 4500.0, 5999.0] {
        jumps(&app, aimed);
    }
    says_it_is_over(&app, 5999.0);
    app.host.advance(1_000);
    assert!(over(&app), "{}", app.state());
    assert_eq!(app.orders("load").len(), 1);
}

#[test]
fn a_film_watched_to_its_end_after_a_jump_is_the_end() {
    let app = plays_with_a_next_title();
    jumps(&app, 3000.0);
    lands(&app, 3000.0);
    says_it_is_over(&app, 3000.0);
    app.host.advance(1_000);
    assert!(over(&app), "{}", app.state());
}

#[test]
fn the_same_place_aimed_at_twice_can_still_be_lost() {
    let app = plays_with_a_next_title();
    jumps(&app, 3000.0);
    lands(&app, 3000.0);
    jumps(&app, 3000.0);
    says_it_is_over(&app, 3000.0);
    assert!(!over(&app));
    assert_eq!(app.orders("load").len(), 2);
}

#[test]
fn a_reserve_read_to_the_last_drop_is_not_the_end_either() {
    let app = plays_with_a_next_title();
    let mut dry = playing(251.0);
    dry["phase"] = json!("ended");
    app.report(1, json!({ "facts": dry }));
    app.report(1, json!({ "notices": [{ "kind": "ended" }] }));
    assert!(!over(&app));
    let loads = app.orders("load");
    assert_eq!(loads.len(), 2, "{}", app.state());
    assert_eq!(loads[1]["load"]["startSeconds"], 251.0);
}

#[test]
fn a_film_kept_on_the_device_has_no_connection_to_lose() {
    let mut app = with_the_film_kept();
    let load = app.open_film();
    assert_eq!(load["kind"], "kept", "{load}");
    app.report(
        1,
        json!({ "facts": playing(240.0), "tracks": listed(), "notices": [{ "kind": "firstFrame" }] }),
    );
    jumps(&app, 3000.0);
    says_it_is_over(&app, 3000.0);
    app.host.advance(1_000);
    assert!(over(&app), "{}", app.state());
    assert_eq!(app.orders("load").len(), 1);
}
