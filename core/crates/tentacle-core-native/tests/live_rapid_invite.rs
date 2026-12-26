//! « LE TÉLÉPHONE SCANNE L'ORDINATEUR » contre un vrai serveur Tentacle et un vrai Jellyfin : DEUX moteurs, un par
//! processus. L'ordinateur, connecté, montre un code (`rapid/invite`) ; le téléphone, sans session, le lit
//! (`rapid/join`) ; l'ordinateur l'apprend (`rapid/asked`), refuse le premier essai, confirme le second ; le
//! téléphone ouvre une session de COMPTE scellée pour sa clé.
//!
//! `RAPID_QR_READER=<programme>` : il reçoit la matrice du QR code sur son entrée (`{ size, rows }`) et rend le texte
//! qu'un appareil photo y lirait — un décodeur qui n'est pas le nôtre. Sans lui, le téléphone tape les six chiffres.
//! Coupé sans `TENTACLE_LIVE=1` ; le serveur doit déclarer `account.quickConnectInvite`.

mod live;

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, channel};
use std::time::Duration;

use serde_json::{Value, json};

const TEST: &str = "a_phone_joins_by_reading_the_code_of_a_connected_computer";
const ROLE: &str = "LIVE_RAPID_ROLE";

/// Le téléphone : lit ce qu'on lui donne à lire (une ligne par essai), dit ce qui lui arrive (`@@…`).
fn phone(server: &str) {
    let engine = live::Engine::start("rapid-phone", "mobile");
    let tell = |line: &str| println!("@@{line}");
    let ways = live::ok(&json!({ "domain": "rapid", "type": "ways", "serverUrl": server }));
    tell(&format!("ways join={} showCode={}", ways["join"], ways["showCode"]));
    for read in std::io::stdin().lock().lines().map_while(Result::ok) {
        if read == "leave" {
            break;
        }
        let scanned = live::ok(&json!({ "domain": "rapid", "type": "scan", "text": read }));
        let reply = live::ask(&json!({ "domain": "rapid", "type": "join", "input": read, "serverUrl": server }));
        tell(&format!("scan={} join={}", scanned["outcome"], live::code(&reply)));
        if reply["status"] != "ok" {
            continue;
        }
        let end = engine.wait_event(Duration::from_secs(40), |event| {
            event["domain"] == "rapid" && event["type"] == "state"
        });
        tell(&format!(
            "state={}",
            end.map_or(Value::Null, |event| event["state"].clone())
        ));
    }
    let current = live::ok(&json!({ "domain": "session", "type": "current" }));
    let entry = live::ok(&json!({ "domain": "rapid", "type": "entry" }));
    tell(&format!(
        "session mode={} user={} invite={}",
        current["mode"], current["userName"], entry["invite"]
    ));
    live::ok(&json!({ "domain": "session", "type": "logout" }));
}

/// Ce qu'un appareil photo lirait du QR code, ou les six chiffres.
fn read_by_the_phone(shown: &Value) -> String {
    let code = shown["code"].as_str().expect("six chiffres").to_owned();
    let Ok(reader) = std::env::var("RAPID_QR_READER") else {
        return code;
    };
    let mut decoder = Command::new(reader)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("le lecteur de QR code démarre");
    let matrix = shown["qr"].to_string();
    decoder
        .stdin
        .take()
        .expect("son entrée")
        .write_all(matrix.as_bytes())
        .expect("la matrice");
    let read = decoder.wait_with_output().expect("il finit");
    let text = String::from_utf8(read.stdout).expect("du texte").trim().to_owned();
    assert!(text.starts_with("tentacle://quick-connect#"), "le QR code se lit");
    assert!(
        !text.contains(live::banc().expect("le banc").token.as_str()),
        "aucun jeton à l'écran"
    );
    text
}

fn hear(said: &Receiver<String>) -> String {
    let line = said.recv_timeout(Duration::from_secs(60)).unwrap_or_default();
    live::report(&format!("téléphone : {line}"));
    line
}

#[test]
fn a_phone_joins_by_reading_the_code_of_a_connected_computer() {
    let Some(banc) = live::banc() else { return };
    if std::env::var(ROLE).as_deref() == Ok("phone") {
        return phone(&banc.server);
    }
    let engine = live::Engine::start("rapid-computer", "desktop");
    live::login_server(&banc, &banc.user, &banc.password);
    assert_eq!(live::ok(&json!({ "domain": "rapid", "type": "entry" }))["invite"], true);

    let mut child = Command::new(std::env::current_exe().expect("cet exécutable"))
        .args(["--exact", TEST, "--nocapture", "--test-threads=1"])
        .env(ROLE, "phone")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("le téléphone démarre");
    let (lines, said) = channel::<String>();
    let stdout = child.stdout.take().expect("sa sortie");
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            if let Some(at) = line.find("@@") {
                let _ = lines.send(line[at + 2..].to_owned());
            }
        }
    });
    let mut read = |text: &str| {
        let stdin = child.stdin.as_mut().expect("l'entrée du téléphone");
        stdin.write_all(format!("{text}\n").as_bytes()).expect("il lit");
    };
    assert_eq!(hear(&said), "ways join=true showCode=true");
    let by_camera = std::env::var("RAPID_QR_READER").is_ok();
    let scanned = if by_camera { "\"invite\"" } else { "\"unknown\"" };

    // Deux essais : « Ce n'est pas moi », puis « Connecter » — un code neuf à chaque fois.
    let mut used = String::new();
    for (gesture, state) in [("deny", "\"denied\""), ("approve", "\"approved\"")] {
        let shown = live::ok(&json!({ "domain": "rapid", "type": "invite" }));
        assert_eq!(shown["outcome"], "open", "{}", shown["code"]);
        let text = read_by_the_phone(&shown);
        read(&text);
        assert_eq!(hear(&said), format!("scan={scanned} join=ok"));
        let asked = engine
            .wait_event(Duration::from_secs(20), |event| event["type"] == "asked")
            .expect("l'ordinateur apprend qui demande");
        let request = &asked["request"];
        live::report(&format!(
            "ordinateur : {} demande ({}, {}), clé vérifiée : {}",
            request["deviceName"], request["kind"], request["origin"], request["keyVerified"]
        ));
        assert_eq!(
            (&request["kind"], &request["grants"]),
            (&json!("mobile"), &json!("account"))
        );
        assert_eq!(request["keyVerified"], by_camera);
        let done = live::ok(&json!({ "domain": "rapid", "type": gesture, "requestId": request["requestId"] }));
        assert_eq!(done["outcome"], "done", "{gesture}");
        assert_eq!(hear(&said), format!("state={state}"));
        if gesture == "deny" {
            // Le même code, lu une seconde fois : il a servi.
            read(&text);
            assert_eq!(hear(&said), format!("scan={scanned} join=rapid_code_used"));
        }
        used = text;
    }
    read(&used);
    assert_eq!(hear(&said), format!("scan={scanned} join=rapid_code_used"));
    read("leave");
    assert_eq!(
        hear(&said),
        format!("session mode=\"server\" user=\"{}\" invite=true", banc.user)
    );
    let _ = child.wait();

    // L'écran quitté : le code ne vaut plus rien, et l'ordinateur n'entend plus parler de rien.
    live::ok(&json!({ "domain": "rapid", "type": "invite" }));
    live::ok(&json!({ "domain": "rapid", "type": "inviteCancel" }));
    engine.drain();
    let late = engine.wait_event(Duration::from_secs(5), |event| event["domain"] == "rapid");
    assert!(late.is_none(), "{late:?}");
    live::ok(&json!({ "domain": "session", "type": "logout" }));
}
