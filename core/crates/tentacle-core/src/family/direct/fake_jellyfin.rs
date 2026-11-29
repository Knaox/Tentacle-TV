//! Un JELLYFIN de doublure pour la Famille sans serveur — il tient ce que le
//! vrai Jellyfin garantit et sur quoi repose la sécurité de `docs/FAMILLE-DIRECT.md` :
//!
//! - les préférences d'affichage d'un compte ne se lisent et ne s'écrivent
//!   qu'avec SON jeton, ou celui d'un ADMINISTRATEUR (sinon 403 —
//!   `RequestHelpers.GetUserId`) ;
//! - créer, supprimer un compte, poser sa politique ou son mot de passe :
//!   administrateur seulement ;
//! - se connecter rend un jeton à qui donne le bon mot de passe ; un mot de
//!   passe reposé RÉVOQUE tous les jetons du compte (10.11, mesuré au banc) ;
//! - Quick Connect : un administrateur autorise un code au nom d'un autre
//!   (`userId`), un compte simple seulement pour lui-même.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use serde_json::{Value, json};

use crate::host::testing::{FakeAnswer, TestHost, json_response};
use crate::host::{HttpMethod, HttpRequest};

#[derive(Clone, Debug)]
pub struct FakeUser {
    pub id: String,
    pub name: String,
    pub admin: bool,
    pub password: String,
    pub policy: Value,
    pub prefs: BTreeMap<String, Value>,
}

#[derive(Default)]
pub struct State {
    pub users: Vec<FakeUser>,
    /// jeton → compte.
    pub tokens: BTreeMap<String, String>,
    pub deleted: Vec<String>,
    /// Les codes Quick Connect : secret → (code, compte autorisé).
    pub quick_connect: BTreeMap<String, (String, Option<String>)>,
    next_id: u32,
}

#[derive(Clone, Default)]
pub struct FakeJellyfin(pub Rc<RefCell<State>>);

fn token_of(request: &HttpRequest) -> Option<String> {
    request.headers.iter().find_map(|(_, value)| {
        let start = value.find("Token=\"")? + 7;
        let end = value[start..].find('"')? + start;
        Some(value[start..end].to_owned())
    })
}

fn split(url: &str) -> (String, BTreeMap<String, String>) {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let path_and_query = rest.find('/').map_or("/", |at| &rest[at..]);
    let (path, query) = path_and_query.split_once('?').unwrap_or((path_and_query, ""));
    let params = query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .map(|(key, value)| (key.to_owned(), value.to_owned()))
        .collect();
    (path.to_owned(), params)
}

fn ok(body: &Value) -> Option<FakeAnswer> {
    Some(Ok(json_response(200, &body.to_string())))
}

fn status(code: u16) -> Option<FakeAnswer> {
    Some(Ok(json_response(code, "")))
}

impl FakeJellyfin {
    pub fn add_user(&self, id: &str, name: &str, admin: bool, token: Option<&str>, password: &str) {
        let mut state = self.0.borrow_mut();
        state.users.push(FakeUser {
            id: id.to_owned(),
            name: name.to_owned(),
            admin,
            password: password.to_owned(),
            policy: json!({ "IsAdministrator": admin, "IsHidden": false, "EnableAllFolders": !admin, "EnabledFolders": ["films"] }),
            prefs: BTreeMap::new(),
        });
        if let Some(token) = token {
            state.tokens.insert(token.to_owned(), id.to_owned());
        }
    }

    pub fn pref(&self, user_id: &str, name: &str) -> Option<Value> {
        let state = self.0.borrow();
        let user = state.users.iter().find(|user| user.id == user_id)?;
        let text = user.prefs.get(&format!("tentacle.{name}"))?.as_str()?.to_owned();
        serde_json::from_str(&text).ok()
    }

    pub fn user(&self, user_id: &str) -> Option<FakeUser> {
        self.0.borrow().users.iter().find(|user| user.id == user_id).cloned()
    }

    /// Branche ce Jellyfin sur le réseau de doublure de l'hôte.
    pub fn serve(&self, host: &TestHost) {
        let me = self.clone();
        host.http.handle(move |request| me.answer(request));
    }

    fn answer(&self, request: &HttpRequest) -> Option<FakeAnswer> {
        let (path, params) = split(&request.url);
        let body: Value = request
            .body
            .as_ref()
            .and_then(|bytes| serde_json::from_slice(bytes).ok())
            .unwrap_or(Value::Null);
        if path == "/Users/AuthenticateByName" {
            return self.authenticate(&body);
        }
        if path == "/QuickConnect/Initiate" {
            let mut state = self.0.borrow_mut();
            state.next_id += 1;
            let (code, secret) = (format!("{:06}", state.next_id), format!("secret-{}", state.next_id));
            state.quick_connect.insert(secret.clone(), (code.clone(), None));
            return ok(&json!({ "Code": code, "Secret": secret }));
        }
        if path == "/Users/AuthenticateWithQuickConnect" {
            return self.quick_connect_session(&body);
        }
        let caller = token_of(request).and_then(|token| self.0.borrow().tokens.get(&token).cloned());
        let Some(caller) = caller else { return status(401) };
        let admin = self.user(&caller).is_some_and(|user| user.admin);
        let mut state = self.0.borrow_mut();
        match (request.method, path.as_str()) {
            (HttpMethod::Get | HttpMethod::Post, "/DisplayPreferences/tentacle") => {
                let target = params.get("userId").cloned().unwrap_or(caller.clone());
                if target != caller && !admin {
                    return status(403);
                }
                let user = state.users.iter_mut().find(|user| user.id == target)?;
                if request.method == HttpMethod::Get {
                    return ok(&json!({ "Id": "tentacle", "Client": "tentacle", "CustomPrefs": user.prefs }));
                }
                user.prefs = body["CustomPrefs"]
                    .as_object()
                    .cloned()
                    .unwrap_or_default()
                    .into_iter()
                    .collect();
                status(204)
            }
            (HttpMethod::Post, "/Users/New") if admin => {
                let name = body["Name"].as_str().unwrap_or_default().to_owned();
                if state.users.iter().any(|user| user.name == name) {
                    return status(400);
                }
                state.next_id += 1;
                let id = format!("{:032x}", 0xabc0_0000_u32 + state.next_id);
                let policy = json!({ "IsAdministrator": false, "IsHidden": false, "EnableContentDownloading": true });
                state.users.push(FakeUser {
                    id: id.clone(),
                    name: name.clone(),
                    admin: false,
                    password: body["Password"].as_str().unwrap_or_default().to_owned(),
                    policy: policy.clone(),
                    prefs: BTreeMap::new(),
                });
                ok(&json!({ "Id": id, "Name": name, "Policy": policy }))
            }
            (HttpMethod::Post, "/Users/Password") if admin => {
                let target = params.get("userId").cloned()?;
                let user = state.users.iter_mut().find(|user| user.id == target)?;
                user.password = body["NewPw"].as_str().unwrap_or_default().to_owned();
                // Jellyfin 10.11 : tous les jetons du compte meurent.
                state.tokens.retain(|_, owner| *owner != target);
                status(204)
            }
            (HttpMethod::Post, "/QuickConnect/Authorize") => {
                let target = params.get("userId").cloned().unwrap_or(caller.clone());
                if target != caller && !admin {
                    return status(403);
                }
                let code = params.get("code").cloned()?;
                let entry = state.quick_connect.values_mut().find(|(known, _)| *known == code)?;
                entry.1 = Some(target);
                ok(&json!(true))
            }
            (method, path) if path.starts_with("/Users/") => {
                let rest = &path["/Users/".len()..];
                let (id, tail) = rest.split_once('/').unwrap_or((rest, ""));
                let at = state.users.iter().position(|user| user.id == id)?;
                match (method, tail) {
                    (HttpMethod::Get, "") if admin || id == caller => {
                        let user = &state.users[at];
                        ok(&json!({ "Id": user.id, "Name": user.name, "Policy": user.policy }))
                    }
                    (HttpMethod::Post, "Policy") if admin => {
                        state.users[at].policy = body;
                        status(204)
                    }
                    (HttpMethod::Delete, "") if admin => {
                        let removed = state.users.remove(at);
                        state.deleted.push(removed.id);
                        status(204)
                    }
                    _ => status(403),
                }
            }
            _ => status(403),
        }
    }

    fn quick_connect_session(&self, body: &Value) -> Option<FakeAnswer> {
        let secret = body["Secret"].as_str()?.to_owned();
        let user_id = self.0.borrow().quick_connect.get(&secret)?.1.clone();
        let Some(user_id) = user_id else { return status(401) };
        let user = self.user(&user_id)?;
        let token = format!("jeton-factice-qc-{}-{secret}", user.id);
        self.0.borrow_mut().tokens.insert(token.clone(), user.id.clone());
        ok(
            &json!({ "User": { "Id": user.id, "Name": user.name, "Policy": user.policy },
            "AccessToken": token, "ServerId": crate::host::testing::TEST_SERVER_ID }),
        )
    }

    fn authenticate(&self, body: &Value) -> Option<FakeAnswer> {
        let mut state = self.0.borrow_mut();
        let name = body["Username"].as_str()?;
        let password = body["Pw"].as_str().unwrap_or_default();
        let Some(user) = state
            .users
            .iter()
            .find(|user| user.name == name && !user.password.is_empty() && user.password == password)
            .cloned()
        else {
            return status(401);
        };
        let token = format!("jeton-factice-{}", user.id);
        state.tokens.insert(token.clone(), user.id.clone());
        ok(
            &json!({ "User": { "Id": user.id, "Name": user.name, "Policy": user.policy },
            "AccessToken": token, "ServerId": crate::host::testing::TEST_SERVER_ID }),
        )
    }
}
