//! Les invitations EN DIRECT, par la porte, sur l'hôte de doublures : un
//! Jellyfin joué par le test (ses comptes, ses groupes SyncPlay, ses sockets).
//! Les formes sont celles du relevé du 24/11 sur Jellyfin 10.11.11.

use std::cell::RefCell;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::HttpMethod;
use crate::host::testing::{TEST_USER_NAME, TestHost, json_response, path_and_query};

const ROOM: &str = "0d3c1b5400004000800000000000a1b2";
const CARRIER: &str = "aa000000000000000000000000000001";

struct Bench {
    host: TestHost,
    events: Rc<RefCell<Vec<Value>>>,
    /// Les appels SyncPlay reçus : (chemin, corps, appareil qui parle).
    calls: Rc<RefCell<Vec<(String, Value, String)>>>,
    /// Les groupes que le faux Jellyfin liste.
    groups: Rc<RefCell<Value>>,
}

fn device_of(headers: &[(String, String)]) -> String {
    let header = headers
        .iter()
        .find(|(name, _)| name.eq_ignore_ascii_case("authorization"))
        .map(|(_, value)| value.as_str())
        .unwrap_or_default();
    let after = header.split("DeviceId=\"").nth(1).unwrap_or_default();
    after.split('"').next().unwrap_or_default().to_owned()
}

impl Bench {
    fn new() -> Self {
        let host = TestHost::with_direct_session();
        let events = Rc::new(RefCell::new(Vec::new()));
        let sink = events.clone();
        host.core().subscribe(move |json| {
            let event: Value = serde_json::from_str(json).unwrap_or(Value::Null);
            if event["domain"] == "watchTogether" && event["type"] == "session" {
                sink.borrow_mut().push(event);
            }
        });
        let calls = Rc::new(RefCell::new(Vec::new()));
        let groups = Rc::new(RefCell::new(json!([])));
        let (seen, listed) = (calls.clone(), groups.clone());
        host.http.handle(move |request| {
            let path = path_and_query(&request.url).to_owned();
            let answer = match path.as_str() {
                "/GetUtcTime" => json!({ "RequestReceptionTime": "2026-11-24T09:00:00Z", "ResponseTransmissionTime": "2026-11-24T09:00:00Z" }),
                "/SyncPlay/List" => listed.borrow().clone(),
                "/Users/Me" => json!({ "Policy": { "SyncPlayAccess": "CreateAndJoinGroups" } }),
                "/Users" => json!([
                    { "Id": "u-moi", "Name": TEST_USER_NAME, "Policy": { "SyncPlayAccess": "CreateAndJoinGroups" } },
                    { "Id": "u-bob", "Name": "Bob", "PrimaryImageTag": "abc", "Policy": { "SyncPlayAccess": "JoinGroups" } },
                    { "Id": "u-enfant", "Name": "Enfant - invite de Bob", "Policy": { "SyncPlayAccess": "None" } }
                ]),
                _ if request.method == HttpMethod::Post && path.starts_with("/SyncPlay/") => {
                    let body = request.body.as_deref().and_then(|bytes| serde_json::from_slice(bytes).ok());
                    seen.borrow_mut()
                        .push((path, body.unwrap_or(Value::Null), device_of(&request.headers)));
                    return Some(Ok(json_response(204, "")));
                }
                _ => return None,
            };
            Some(Ok(json_response(200, &answer.to_string())))
        });
        Self {
            host,
            events,
            calls,
            groups,
        }
    }

    fn ask(&self, kind: &str, fields: Value) -> Value {
        let mut intent = fields.as_object().cloned().unwrap_or_default();
        intent.insert("domain".to_owned(), json!("watchTogether"));
        intent.insert("type".to_owned(), json!(kind));
        let reply = self.host.ask(Value::Object(intent));
        self.host.settle();
        reply
    }

    /// Le faux Jellyfin dit quelque chose à la session PRINCIPALE (la première socket ouverte).
    fn update(&self, kind: &str, data: Value) {
        let socket = self
            .host
            .sockets
            .opened()
            .first()
            .cloned()
            .expect("la socket de la séance");
        let message =
            json!({ "MessageType": "SyncPlayGroupUpdate", "Data": { "GroupId": ROOM, "Type": kind, "Data": data } });
        socket.server_sends(&message.to_string());
        self.host.settle();
    }

    fn calls(&self) -> Vec<(String, Value, String)> {
        std::mem::take(&mut *self.calls.borrow_mut())
    }

    fn last_view(&self) -> Value {
        self.events
            .borrow()
            .last()
            .map(|event| event["view"].clone())
            .unwrap_or(Value::Null)
    }
}

#[test]
fn an_invitation_is_carried_by_a_second_session_and_withdrawn_when_the_guest_arrives() {
    let bench = Bench::new();
    assert_eq!(bench.ask("sessionOpen", json!({}))["status"], "ok");
    assert_eq!(
        bench.ask("syncplayCreate", json!({ "groupName": "Groupe de Knaoxtest" }))["status"],
        "ok"
    );
    bench.update("GroupJoined", json!({ "GroupId": ROOM, "GroupName": "Groupe de Knaoxtest", "State": "Idle", "Participants": [TEST_USER_NAME] }));
    // La salle offre « Inviter » à qui peut créer un groupe (SyncPlay n'a pas d'hôte).
    let view = bench.ask("sessionView", json!({}))["data"].clone();
    assert_eq!(view["mayInvite"], true, "{view}");
    // La liste à inviter : ni soi, ni l'invité de la Famille (SyncPlay interdit) ; la photo de Bob suit.
    let candidates = bench.ask("inviteCandidates", json!({ "query": "" }))["data"].clone();
    assert_eq!(candidates.as_array().map(Vec::len), Some(1), "{candidates}");
    assert_eq!(candidates[0]["user"]["id"], "u-bob");
    assert!(
        candidates[0]["face"]["photo"]
            .as_str()
            .is_some_and(|url| url.contains("/Users/u-bob/Images/Primary"))
    );
    bench.calls();
    let bob = json!({ "id": "u-bob", "name": "Bob", "hasAvatar": true, "isOnline": false });
    assert_eq!(bench.ask("sessionInvite", json!({ "users": [bob] }))["data"], 1);
    // Le groupe porteur : créé par l'appareil SUFFIXÉ, son nom dit qui et où.
    let calls = bench.calls();
    let (path, body, device) = calls.last().expect("un appel SyncPlay");
    assert_eq!(path, "/SyncPlay/New");
    assert_eq!(
        body["GroupName"],
        format!("Invitation → Bob | Groupe de Knaoxtest | tentacle:1:{ROOM}")
    );
    assert!(device.ends_with(".invite"), "{device}");
    // Une socket de plus, pour le porteur : si l'app s'arrête, Jellyfin défait le groupe porteur.
    assert_eq!(bench.host.sockets.opened().len(), 2);
    assert_eq!(bench.last_view()["pendingInvites"][0]["username"], "Bob");
    // Bob arrive : l'invitation a abouti, le porteur quitte son groupe.
    bench.update("UserJoined", json!("Bob"));
    let calls = bench.calls();
    assert!(
        calls
            .iter()
            .any(|(path, _, device)| path == "/SyncPlay/Leave" && device.ends_with(".invite")),
        "{calls:?}"
    );
    assert_eq!(bench.last_view()["pendingInvites"], json!([]));
    // Sa photo, que SyncPlay ne dit pas, vient de l'annuaire.
    let faces = bench.last_view()["memberFaces"].clone();
    assert!(
        faces
            .as_array()
            .is_some_and(|faces| faces.iter().any(|face| face["photo"].is_string())),
        "{faces}"
    );
}

#[test]
fn a_named_account_reads_its_invitation_accepts_it_or_forgets_it() {
    let bench = Bench::new();
    let carrier = format!("Invitation → {TEST_USER_NAME}, Dan | Groupe de Bob | tentacle:1:{ROOM}");
    *bench.groups.borrow_mut() = json!([
        { "GroupId": ROOM, "GroupName": "Groupe de Bob", "State": "Idle", "Participants": ["Bob"] },
        { "GroupId": CARRIER, "GroupName": carrier, "State": "Idle", "Participants": ["Bob"] }
    ]);
    // La séance s'ouvre : la veille lit la liste, l'invitation arrive (l'avis, la boîte).
    assert_eq!(bench.ask("sessionOpen", json!({}))["status"], "ok");
    let event = bench.events.borrow().last().cloned().expect("la séance se dit");
    assert_eq!(event["invite"]["fromUsername"], "Bob", "{event}");
    assert_eq!(event["toasts"][0]["key"], "invitedBy");
    assert_eq!(event["view"]["invites"][0]["groupId"], ROOM);
    // Le salon, lui, ne montre pas le groupe porteur.
    let lobby = bench.ask("syncplayLobby", json!({}))["data"].clone();
    assert_eq!(lobby["groups"].as_array().map(Vec::len), Some(1), "{lobby}");
    // Relue six secondes plus tard : toujours là, mais rien de neuf à dire.
    let said = bench.events.borrow().len();
    bench.host.advance(6_000);
    assert_eq!(bench.events.borrow().len(), said);
    // Refusée : oubliée sur cet appareil, même si le porteur est toujours listé.
    assert_eq!(
        bench.ask("sessionRespond", json!({ "inviteId": CARRIER, "accept": false }))["status"],
        "ok"
    );
    bench.host.advance(6_000);
    assert_eq!(bench.last_view()["invites"], json!([]));
    assert!(bench.calls().iter().all(|(path, ..)| path != "/SyncPlay/Join"));
}

#[test]
fn accepting_joins_the_group_the_invitation_names() {
    let bench = Bench::new();
    let carrier = format!("Invitation → {TEST_USER_NAME} | Groupe de Bob | tentacle:1:{ROOM}");
    *bench.groups.borrow_mut() = json!([
        { "GroupId": ROOM, "GroupName": "Groupe de Bob", "State": "Playing", "Participants": ["Bob"] },
        { "GroupId": CARRIER, "GroupName": carrier, "State": "Idle", "Participants": ["Bob"] }
    ]);
    bench.ask("sessionOpen", json!({}));
    assert_eq!(
        bench.ask("sessionRespond", json!({ "inviteId": CARRIER, "accept": true }))["status"],
        "ok"
    );
    let calls = bench.calls();
    let (_, body, device) = calls
        .iter()
        .find(|(path, ..)| path == "/SyncPlay/Join")
        .expect("rejoindre");
    assert_eq!(body["GroupId"], ROOM);
    assert!(!device.ends_with(".invite"), "c'est la session principale qui rejoint");
    // Une invitation qui n'est plus là se refuse proprement.
    let gone = bench.ask("sessionRespond", json!({ "inviteId": "inconnue", "accept": true }));
    assert_eq!(gone["code"], "wt_invite_gone", "{gone}");
}
