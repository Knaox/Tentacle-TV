use std::future::Future;
use std::pin::Pin;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::TestHost;
use crate::library::remote::fetch::join_all;

const LAYOUT: &str = "/api/preferences/home-layout";

#[test]
fn deux_lectures_du_serveur_en_vol_ne_font_partir_qu_une_requete_sauf_par_dessus_une_ecriture() {
    let host = TestHost::with_server_session();
    host.http.json(HttpMethod::Get, LAYOUT, 200, r#"{"rows":[]}"#);
    host.http.json(HttpMethod::Put, LAYOUT, 200, "{}");
    host.http.latency(&host.time, 40);
    let client = host.context().tentacle().expect("une session par le serveur");
    let before = host.http.count(HttpMethod::Get, LAYOUT);
    // L'accueil et la page entière lisent la mise en page ENSEMBLE : une seule requête part.
    type Read<'a> = Pin<Box<dyn Future<Output = Result<Value, crate::session::TentacleError>> + 'a>>;
    let answers = host.block_on(join_all(vec![
        Box::pin(client.get::<Value>(LAYOUT)) as Read<'_>,
        Box::pin(client.get::<Value>(LAYOUT)),
    ]));
    assert!(answers.iter().all(Result::is_ok), "les deux ont la réponse");
    assert_eq!(host.http.count(HttpMethod::Get, LAYOUT) - before, 1);
    // Une lecture en vol, une écriture qui part, puis la même lecture : elle ne rejoint pas la
    // première (partie avant l'écriture), elle repart — elle aura l'état d'après.
    let before = host.http.count(HttpMethod::Get, LAYOUT);
    let timers = host.context().timers.clone();
    let first = async {
        client.get::<Value>(LAYOUT).await.expect("lue");
    };
    let write = async {
        timers.wait(10).await;
        client
            .write(HttpMethod::Put, LAYOUT, Some(&json!({ "rows": [] })))
            .await
            .expect("écrite");
    };
    let after = async {
        timers.wait(20).await;
        client.get::<Value>(LAYOUT).await.expect("relue");
    };
    host.block_on(join_all(vec![
        Box::pin(first) as Pin<Box<dyn Future<Output = ()> + '_>>,
        Box::pin(write),
        Box::pin(after),
    ]));
    assert_eq!(host.http.count(HttpMethod::Get, LAYOUT) - before, 2);
}
