//! La tenue à jour AU LANCEMENT de l'app (vague 4L, L-10 : « les nouvelles musiques d'une playlist gardée ne se
//! gardent pas au démarrage ») : le bureau lit la portée de la musique gardée (`offlineLive`) dès que la séance est
//! posée, AVANT que la configuration du serveur ait répondu — elle disait alors `library: false`, le relevé complet
//! ne partait pas et rien ne le rappelait. Et une app lancée sans serveur relève tout quand il revient (une garde :
//! l'état du réseau est noté dès l'allumage, `offline_sync_auto.rs` — le sondeur, lui, le rattrapait déjà par un
//! changement intermédiaire de sa vue).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use serde_json::json;

use crate::host::HttpResponse;

use super::keep_up::{P1, bench_with_kept, id, octave, ok, serve_only, statuses};

#[test]
fn au_lancement_la_portee_attend_ce_que_le_serveur_sait_faire_et_le_releve_part() {
    let bench = bench_with_kept();
    // Pendant que l'app était fermée, T3 est entré dans la playlist ; la configuration du serveur n'est pas lue.
    let asked = serve_only(&bench, Rc::new(RefCell::new(vec![1, 2, 3])));
    let live = octave(&bench, json!({ "type": "offlineLive", "native": true }));
    let surface = ok(&live)["surface"].clone();
    assert_eq!(
        surface["library"], true,
        "la portée se lit sur ce que le serveur sait faire : {live}"
    );
    ok(&octave(
        &bench,
        json!({ "type": "offlineSyncAuto", "on": true, "surface": surface }),
    ));
    bench.host.settle();
    assert_eq!(
        asked.borrow().len(),
        1,
        "le relevé complet relit la playlist gardée {P1}"
    );
    let keys: Vec<String> = statuses(&bench).into_iter().map(|(key, _)| key).collect();
    assert!(keys.contains(&format!("jf:{}", id(3))), "T3 se garde : {keys:?}");
}

#[test]
fn lancee_sans_serveur_l_app_releve_tout_quand_il_revient() {
    let bench = bench_with_kept();
    let asked = serve_only(&bench, Rc::new(RefCell::new(vec![1, 2, 3])));
    bench.host.ask(json!({ "domain": "capabilities", "type": "refresh" }));
    // La sonde du réseau : le serveur ne répond pas au lancement (réveil du Mac, VPN pas encore monté)…
    let up = Rc::new(Cell::new(false));
    let health = up.clone();
    bench.host.http.handle(move |request| {
        let body = if request.url.contains("/api/health") {
            r#"{"status":"ok"}"#
        } else if request.url.contains("/System/Info/Public") {
            r#"{"Id":"jf"}"#
        } else {
            return None;
        };
        let status = if health.get() { 200 } else { 500 };
        Some(Ok(HttpResponse {
            status,
            headers: Vec::new(),
            body: body.as_bytes().to_vec(),
        }))
    });
    for _ in 0..3 {
        bench.host.ask(json!({ "domain": "connectivity", "type": "probe" }));
    }
    let view = bench.host.ask(json!({ "domain": "connectivity", "type": "view" }));
    assert_eq!(view["data"]["reachable"], false, "{view}");
    // … et c'est là que l'hôte allume la tenue à jour.
    let surface = json!({ "visible": true, "library": true, "externalFrom": null });
    ok(&octave(
        &bench,
        json!({ "type": "offlineSyncAuto", "on": true, "surface": surface }),
    ));
    bench.host.settle();
    assert!(asked.borrow().is_empty(), "hors ligne, rien ne part");
    up.set(true);
    // Le sondeur rebascule après deux sondes réussies et 10 s de tenue (`monitor.rs`, `HYSTERESIS`).
    for _ in 0..3 {
        bench.host.advance(11_000);
        bench.host.ask(json!({ "domain": "connectivity", "type": "probe" }));
    }
    let view = bench.host.ask(json!({ "domain": "connectivity", "type": "view" }));
    assert_eq!(view["data"]["reachable"], true, "{view}");
    bench.host.settle();
    assert_eq!(
        asked.borrow().len(),
        1,
        "le serveur revenu, le relevé complet du lancement part"
    );
    let keys: Vec<String> = statuses(&bench).into_iter().map(|(key, _)| key).collect();
    assert!(keys.contains(&format!("jf:{}", id(3))), "T3 se garde : {keys:?}");
}
