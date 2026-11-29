//! Watch Together EN DIRECT (SyncPlay de Jellyfin), à DEUX comptes et DEUX moteurs : ce processus
//! (Knaoxtest) crée un groupe ; il relance son propre exécutable en enfant (un second moteur, Knaoxtest2),
//! qui voit le groupe dans la liste, le rejoint, s'y voit à deux, puis le quitte. Coupé sans `TENTACLE_LIVE=1`.

mod live;

use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc::channel;
use std::time::{Duration, Instant};

use serde_json::{Value, json};

const TEST: &str = "two_accounts_meet_in_a_syncplay_group";
const GROUP: &str = "Recette refonte";

fn wt(kind: &str, fields: Value) -> Value {
    let mut intent = json!({ "domain": "watchTogether", "type": kind });
    if let (Some(intent), Some(fields)) = (intent.as_object_mut(), fields.as_object()) {
        intent.extend(fields.clone());
    }
    live::ask(&intent)
}

/// Les participants de la salle que le moteur connaît (attend qu'il y en ait `count`).
fn participants_at_least(count: usize, within: Duration) -> Value {
    let deadline = Instant::now() + within;
    loop {
        let room = wt("syncplayRoom", json!({}));
        let people = room["data"]["members"].as_array().map_or(0, Vec::len);
        if people >= count || Instant::now() > deadline {
            return room;
        }
        std::thread::sleep(Duration::from_millis(300));
    }
}

/// L'ENFANT : le second compte rejoint le groupe, le dit (`@@joined <n>`), attend « leave » sur son entrée.
fn joiner(banc: &live::Banc) {
    let _engine = live::Engine::start("wt-joiner", "tv");
    live::login_direct(banc, &banc.user, &banc.password);
    let deadline = Instant::now() + Duration::from_secs(20);
    let group = loop {
        let groups = wt("syncplayGroups", json!({}));
        let found = groups["data"]
            .as_array()
            .and_then(|all| all.iter().find(|g| g["groupName"] == GROUP).cloned());
        if let Some(found) = found {
            break found;
        }
        assert!(
            Instant::now() < deadline,
            "le groupe n'apparaît pas dans la liste : {groups}"
        );
        std::thread::sleep(Duration::from_millis(500));
    };
    println!("@@seen {}", group["participants"].as_array().map_or(0, Vec::len));
    let joined = wt("syncplayJoin", json!({ "groupId": group["groupId"] }));
    println!("@@join {}", live::code(&joined));
    let room = participants_at_least(2, Duration::from_secs(15));
    println!("@@joined {}", room["data"]["members"].as_array().map_or(0, Vec::len));
    let _ = std::io::stdout().flush();
    let mut line = String::new();
    let _ = std::io::stdin().read_line(&mut line);
    println!("@@left {}", live::code(&wt("syncplayLeave", json!({}))));
}

#[test]
fn two_accounts_meet_in_a_syncplay_group() {
    let Some(banc) = live::banc() else { return };
    if std::env::var("LIVE_WT_ROLE").as_deref() == Ok("joiner") {
        joiner(&banc);
        return;
    }
    let _engine = live::Engine::start("wt-host", "mobile");
    live::login_direct(&banc, &banc.user, &banc.password);
    // Un groupe d'un essai précédent coupé en route : on le quitte d'abord (sans effet sinon).
    let _ = wt("syncplayLeave", json!({}));
    let created = wt("syncplayCreate", json!({ "groupName": GROUP }));
    live::report(&format!("watchTogether/syncplayCreate : {}", live::code(&created)));
    assert_eq!(live::code(&created), "ok");
    let room = participants_at_least(1, Duration::from_secs(10));
    live::report(&format!(
        "salle de l'hôte : {}",
        room["data"]
            .as_object()
            .map(|o| o.keys().cloned().collect::<Vec<_>>().join(","))
            .unwrap_or_default()
    ));
    assert!(room["data"].is_object(), "l'hôte connaît sa salle : {room}");

    // Le second moteur, dans un autre processus.
    let mut child = Command::new(std::env::current_exe().expect("cet exécutable"))
        .args(["--exact", TEST, "--nocapture", "--test-threads=1"])
        .envs(live::swapped_env(&banc))
        .env("LIVE_WT_ROLE", "joiner")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .expect("l'enfant démarre");
    let (lines, said) = channel::<String>();
    let stdout = child.stdout.take().expect("sa sortie");
    std::thread::spawn(move || {
        for line in BufReader::new(stdout).lines().map_while(Result::ok) {
            // La ligne du harnais de test (« test … ... ») précède parfois la nôtre sur la même ligne.
            if let Some(at) = line.find("@@") {
                let _ = lines.send(line[at + 2..].to_owned());
            }
        }
    });
    let mut heard = Vec::new();
    while let Ok(line) = said.recv_timeout(Duration::from_secs(60)) {
        live::report(&format!("enfant : {line}"));
        let done = line.starts_with("joined");
        heard.push(line);
        if done {
            break;
        }
    }
    let both = participants_at_least(2, Duration::from_secs(15));
    let seen_by_host = both["data"]["members"].as_array().map_or(0, Vec::len);
    live::report(&format!("l'hôte voit {seen_by_host} participants"));

    let _ = child.stdin.as_mut().map(|stdin| stdin.write_all(b"leave\n"));
    if let Ok(line) = said.recv_timeout(Duration::from_secs(20)) {
        live::report(&format!("enfant : {line}"));
        heard.push(line);
    }
    let _ = child.wait();
    let left = wt("syncplayLeave", json!({}));
    live::report(&format!("watchTogether/syncplayLeave (hôte) : {}", live::code(&left)));

    assert!(
        heard.iter().any(|line| line.starts_with("seen")),
        "l'enfant voit le groupe : {heard:?}"
    );
    assert!(
        heard.iter().any(|line| line == "join ok"),
        "l'enfant rejoint : {heard:?}"
    );
    assert!(
        heard.iter().any(|line| line == "joined 2"),
        "l'enfant se voit à deux : {heard:?}"
    );
    assert_eq!(seen_by_host, 2, "l'hôte se voit à deux");
}
