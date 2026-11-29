//! La mesure du débit PAR LA PORTE, réseau compris, dans les deux modes : le
//! témoin part par le client de la session, la mesure est tenue par le cœur,
//! un titre la lit une fois — et l'épisode suivant la refait.

use std::cell::Cell;
use std::rc::Rc;

use serde_json::{Value, json};

use super::door_net_testing::{Mode, both_modes};
use crate::host::HttpMethod;
use crate::host::testing::{TestHost, json_response, path_and_query};

const PROBE: &str = "GET /Playback/BitrateTest?size=1000";
const WITNESS: &str = "GET /Playback/BitrateTest?size=3000000";

/// Le lien du test : sa latence (ms) et son débit (bits/s). Chaque témoin
/// prend le temps qu'il prendrait sur ce lien — l'horloge avance d'autant.
type Link = Rc<Cell<(u64, f64)>>;

fn link_of(mode: &Mode, latency_ms: u64, bps: f64) -> Link {
    let link: Link = Rc::new(Cell::new((latency_ms, bps)));
    let (wire, time) = (link.clone(), mode.host.time.clone());
    let prefix = if mode.name == "direct" { "" } else { "/api/jellyfin" };
    mode.host.http.handle(move |request| {
        let asked = path_and_query(&request.url).strip_prefix(prefix)?;
        let size: f64 = asked.strip_prefix("/Playback/BitrateTest?size=")?.parse().ok()?;
        let (latency_ms, bps) = wire.get();
        if bps <= 0.0 {
            // Un débit nul : Jellyfin refuse le témoin.
            return Some(Ok(json_response(500, "")));
        }
        let transfer_ms = (size * 8_000.0 / bps).round() as u64;
        time.jump_to(time.elapsed_ms() + latency_ms + transfer_ms);
        Some(Ok(json_response(200, "")))
    });
    link
}

fn bitrate(answer: &Value) -> Option<f64> {
    answer["bitrate"].as_f64()
}

#[test]
fn the_core_measures_the_link_of_its_mode_and_keeps_the_measure_ten_minutes() {
    for mode in both_modes() {
        // 20 ms de latence, 50 Mb/s : le témoin (3 Mo) met 480 ms de plus que la sonde.
        link_of(&mode, 20, 50_000_000.0);
        let measured = mode.ask(json!({ "type": "measureBitrate" }));
        assert_eq!(bitrate(&measured), Some(50_000_000.0), "{}", mode.name);
        // La latence d'abord (deux petites requêtes), puis le témoin, deux passes.
        assert_eq!(mode.sent_lines(), [PROBE, PROBE, WITNESS, WITNESS], "{}", mode.name);
        mode.assert_authenticated();

        // Fraîche : relue sans rien redemander.
        assert_eq!(
            bitrate(&mode.ask(json!({ "type": "cachedBitrate" }))),
            Some(50_000_000.0)
        );
        assert_eq!(
            bitrate(&mode.ask(json!({ "type": "measureBitrate" }))),
            Some(50_000_000.0)
        );
        assert_eq!(mode.sent_lines().len(), 4, "{}", mode.name);

        // Dix minutes plus tard elle ne vaut plus : aucun plafond, puis une nouvelle mesure.
        mode.host.advance(600_001);
        assert_eq!(bitrate(&mode.ask(json!({ "type": "cachedBitrate" }))), None);
        assert_eq!(
            bitrate(&mode.ask(json!({ "type": "measureBitrate" }))),
            Some(50_000_000.0)
        );
        assert_eq!(mode.sent_lines().len(), 8, "{}", mode.name);
    }
}

#[test]
fn a_title_reads_the_measure_once_and_the_next_episode_measures_again() {
    for mode in both_modes() {
        let link = link_of(&mode, 20, 50_000_000.0);
        let events = super::door_outage_tests::Player::on(mode.host.clone());
        let item = |id: &str| mode.ask(json!({ "type": "itemBitrate", "itemId": id }));
        let pending = |id: &str| mode.ask(json!({ "type": "itemBitratePending", "itemId": id }));

        // À l'accueil : la mesure part en tâche de fond, la porte répond tout de suite.
        assert_eq!(mode.ask(json!({ "type": "primeBitrate" })), Value::Null);
        mode.host.settle();
        assert_eq!(mode.sent_lines().len(), 4, "{}", mode.name);
        // Le premier titre lu prend la mesure de l'accueil telle quelle, sans attendre.
        assert_eq!(pending("ep1"), false);
        assert_eq!(
            item("ep1"),
            json!({ "bitrate": 50_000_000.0, "remeasured": false }),
            "{}",
            mode.name
        );
        assert_eq!(item("ep1")["remeasured"], false, "le même titre garde sa mesure");
        assert_eq!(mode.sent_lines().len(), 4, "{}", mode.name);

        // L'épisode suivant : le lien a changé (24 Mb/s) — il refait la mesure, et l'attend.
        link.set((20, 24_000_000.0));
        assert_eq!(pending("ep2"), true);
        assert_eq!(
            item("ep2"),
            json!({ "bitrate": 24_000_000.0, "remeasured": true }),
            "{}",
            mode.name
        );
        assert_eq!(
            mode.sent_lines()[4..],
            [PROBE, PROBE, WITNESS, WITNESS],
            "{}",
            mode.name
        );
        assert_eq!(pending("ep2"), false);
        assert_eq!(
            events.said(),
            vec![json!({ "domain": "playback", "type": "itemBitrateSettled", "itemId": "ep2" })]
        );

        // Un lien lent (4 Mb/s : six secondes par témoin) : l'attente est bornée, l'ancienne sert de repli…
        link.set((20, 4_000_000.0));
        assert_eq!(
            item("ep3"),
            json!({ "bitrate": 24_000_000.0, "remeasured": true }),
            "{}",
            mode.name
        );
        // … et la mesure, allée au bout en tâche de fond, vaut pour la suite : 3 Mo en
        // 6,020 s moins 22 ms de latence.
        let slow = (24_000_000.0_f64 / (6_020.0 / 1_000.0 - 22.0 / 1_000.0)).round();
        assert_eq!(bitrate(&mode.ask(json!({ "type": "cachedBitrate" }))), Some(slow));
        assert_eq!(item("ep3")["bitrate"], json!(slow));

        // Jellyfin refuse le témoin : jamais « aucune » quand on en avait une.
        link.set((20, 0.0));
        mode.ask(json!({ "type": "resetItemBitrate" }));
        assert_eq!(
            item("ep4")["remeasured"],
            false,
            "le propriétaire oublié, le premier lu ne remesure pas"
        );
        assert_eq!(
            item("ep5"),
            json!({ "bitrate": slow, "remeasured": true }),
            "{}",
            mode.name
        );
        mode.assert_authenticated();
    }
}

#[test]
fn a_witness_past_the_delay_gives_an_upper_bound_and_a_silent_probe_nothing() {
    for mode in both_modes() {
        // 2 Mb/s : le témoin mettrait douze secondes — coupé à huit, après deux sondes de 34 ms.
        let link = link_of(&mode, 30, 2_000_000.0);
        let bound = bitrate(&mode.ask(json!({ "type": "measureBitrate" })));
        assert_eq!(bound, Some((24_000_000.0_f64 / (8.0 - 0.034)).round()), "{}", mode.name);
        assert_eq!(
            mode.sent_lines(),
            [PROBE, PROBE, WITNESS],
            "{} : sans seconde passe",
            mode.name
        );

        // Une sonde muette ne dit rien du débit : pas de mesure, pas de témoin — et l'ancienne reste.
        mode.host.advance(600_001);
        link.set((9_000, 100_000_000.0));
        assert_eq!(
            bitrate(&mode.ask(json!({ "type": "measureBitrate" }))),
            None,
            "{}",
            mode.name
        );
        assert_eq!(mode.sent_lines().len(), 4, "{}", mode.name);
    }
}

#[test]
fn two_measures_asked_together_share_one_and_no_session_means_no_measure() {
    for mode in both_modes() {
        link_of(&mode, 10, 100_000_000.0);
        let results = Rc::new(std::cell::RefCell::new(Vec::new()));
        for _ in 0..2 {
            let (core, sink) = (mode.host.core(), results.clone());
            mode.host.spawn(async move {
                let reply = core.dispatch(r#"{"domain":"playback","type":"measureBitrate"}"#).await;
                sink.borrow_mut().push(reply);
            });
        }
        mode.host.settle();
        assert_eq!(results.borrow().len(), 2, "{}", mode.name);
        assert_eq!(results.borrow()[0], results.borrow()[1]);
        assert!(
            results.borrow()[0].contains(r#""bitrate":100000000.0"#),
            "{}",
            mode.name
        );
        assert_eq!(
            mode.sent_lines().len(),
            4,
            "{} : une seule mesure est partie",
            mode.name
        );
    }

    // Personne n'est connecté : rien ne part, rien n'est refusé.
    let nobody = TestHost::new();
    for kind in ["measureBitrate", "cachedBitrate"] {
        let reply = nobody.ask(json!({ "domain": "playback", "type": kind }));
        assert_eq!(reply["data"], json!({ "bitrate": null }));
    }
    let item = nobody.ask(json!({ "domain": "playback", "type": "itemBitrate", "itemId": "ep1" }));
    assert_eq!(item["data"], json!({ "bitrate": null, "remeasured": false }));
    assert_eq!(nobody.http.count(HttpMethod::Get, "/Playback/BitrateTest"), 0);
}
