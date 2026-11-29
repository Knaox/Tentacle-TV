//! Ce qui RÉVEILLE la sonde : une requête de l'app qui échoue façon panne (`looksLikeOutage` de CEF).

use std::cell::Cell;
use std::rc::Rc;

use crate::host::testing::TestHost;

#[test]
fn a_restarting_answer_wakes_the_probe_like_a_transport_failure() {
    use crate::host::{HttpMethod, HttpRequest};
    use crate::net::{Upstream, send_with_retry};
    // Jellyfin arrêté derrière un Tentacle qui répond : le relais rend 502 (banc, 29/11). Sans
    // ce signal, la sonde en ligne (`/api/health` seul) ne voyait jamais la panne.
    let host = TestHost::new();
    let suspects = Rc::new(Cell::new(0));
    let counter = suspects.clone();
    host.context().net.on_suspect(move || counter.set(counter.get() + 1));
    host.http.json(HttpMethod::Get, "/Items", 502, "{}");
    let context = host.context();
    let request = HttpRequest::get("http://s.test/Items");
    let answer = host.block_on(send_with_retry(&context, request, Upstream::Jellyfin, "/Items"));
    assert_eq!(answer.map(|response| response.status), Ok(502));
    assert!(suspects.get() >= 1, "la sonde est réveillée");
}
