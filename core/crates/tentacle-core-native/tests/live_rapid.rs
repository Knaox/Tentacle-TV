//! La CONNEXION RAPIDE contre un vrai serveur Tentacle et un vrai Jellyfin (le banc) : le moteur d'un
//! « ordinateur » demande un code au serveur, un compte le valide depuis sa session personnelle — avec la clé
//! LUE DANS LE LIEN du QR code, comme un téléphone qui l'aurait visé —, et le moteur retire une session de
//! COMPTE scellée pour sa clé (`ring` ici, `crypto` de Node là-bas : la preuve que les deux s'entendent).
//! Coupé sans `TENTACLE_LIVE=1` ; le serveur doit déclarer `account.quickConnect` (`BANC_SERVER_URL`).

mod live;

use std::time::Duration;

use live::http;
use serde_json::json;

#[test]
fn a_computer_connects_by_a_code_approved_from_a_personal_session() {
    let Some(banc) = live::banc() else { return };
    let engine = live::Engine::start("rapid", "desktop");

    let started = live::ok(&json!({ "domain": "rapid", "type": "start", "serverUrl": banc.server }));
    let code = started["code"].as_str().expect("un code").to_owned();
    let link = started["link"].as_str().expect("le lien du QR code").to_owned();
    live::report(&format!(
        "code : {} chiffres, par {}, serveur « {} »",
        code.len(),
        started["via"],
        started["serverName"]
    ));
    assert_eq!(code.len(), 6);
    assert_eq!(started["via"], "server");
    // La clé publique de l'appareil est dans le lien : le téléphone la donne au serveur.
    let key = link
        .split('&')
        .find_map(|field| field.strip_prefix("k="))
        .expect("la clé de l'appareil dans le lien")
        .to_owned();
    assert_eq!(key.len(), 43, "32 octets en base64url");
    // La matrice du QR code part avec le code ; `RAPID_QR_DUMP` la garde pour la relire au banc par un
    // décodeur qui n'est pas le nôtre (`qr-relire.swift` : Vision et Core Image).
    let qr = started["qr"].clone();
    assert!(
        qr["size"].as_u64().is_some_and(|size| (41..=45).contains(&size)),
        "matrice : {qr}"
    );
    if let Ok(path) = std::env::var("RAPID_QR_DUMP") {
        let dump = json!({ "link": link, "qr": qr });
        std::fs::write(path, dump.to_string()).expect("la matrice écrite");
    }

    // Le compte regarde ce qu'il s'apprête à valider, avec SON jeton personnel.
    let lookup = format!("{}/api/quick-connect/lookup", banc.server);
    let found = http::request(
        "POST",
        &lookup,
        Some(&banc.token),
        Some(&json!({ "code": code, "key": key })),
    );
    let request = found.json();
    live::report(&format!(
        "lookup : {} — {}, {}, clé vérifiée : {}",
        found.status, request["grants"], request["origin"], request["keyVerified"]
    ));
    assert_eq!(found.status, 200);
    assert_eq!(request["grants"], "account");
    assert_eq!(request["keyVerified"], true);

    let approve = format!("{}/api/quick-connect/approve", banc.server);
    let approved = http::request(
        "POST",
        &approve,
        Some(&banc.token),
        Some(&json!({ "requestId": request["requestId"] })),
    );
    live::report(&format!("approve : {}", approved.status));
    assert_eq!(approved.status, 200, "le serveur valide : {}", approved.json());

    let outcome = engine.wait_event(Duration::from_secs(20), |event| {
        event["domain"] == "rapid" && event["type"] == "state"
    });
    live::report(&format!(
        "rapid/state : {}",
        outcome
            .as_ref()
            .map_or("(rien en 20 s)".to_owned(), |event| event["state"].to_string())
    ));
    assert_eq!(outcome.map(|event| event["state"].clone()), Some(json!("approved")));

    let current = live::ok(&json!({ "domain": "session", "type": "current" }));
    live::report(&format!(
        "session : mode {} au nom de {}",
        current["mode"], current["userName"]
    ));
    assert_eq!(current["mode"], "server");
    assert_eq!(
        current["userName"],
        banc.user.as_str(),
        "la session est celle du compte qui a validé"
    );

    // La session vaut vraiment : le serveur la reconnaît comme PERSONNELLE, et elle est au registre.
    let entry = live::ok(&json!({ "domain": "rapid", "type": "entry" }));
    assert_eq!(entry["available"], true);
    let sessions = live::ok(&json!({ "domain": "rapid", "type": "sessions" }));
    let mine = sessions.as_array().expect("une liste").len();
    live::report(&format!("sessions ouvertes par code pour ce compte : {mine}"));
    assert!(mine >= 1);

    // Ménage : l'appareil se déconnecte (le serveur ferme la session chez Jellyfin et la retire du registre).
    live::ok(&json!({ "domain": "session", "type": "logout" }));
}
